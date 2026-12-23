// SPDX-FileCopyrightText: Copyright 2023 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

#![cfg_attr(windows, feature(abi_vectorcall))]
use ext_php_rs::class::RegisteredClass;
use ext_php_rs::convert::{FromZval, IntoZval};
use ext_php_rs::exception::PhpResult;
use ext_php_rs::ffi::{ext_php_rs_compiler_globals, zend_hash_str_find_ptr_lc};
use ext_php_rs::flags::DataType;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendClassObject, ZendHashTable, ZendObject, Zval};
use ext_php_rs::zend::{ce, ClassEntry};
use json5::{ErrorCode, Position};
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::cell::Cell;
use std::convert::Infallible;
use std::fmt::{self, Formatter};
use std::marker::PhantomData;

/// The highest depth that has an effect, however high `$depth` is
///
/// Parsing is recursive, so without a limit, deeply nested documents overflow the stack. In a release
/// build, this many levels fit into the 2 MB that a PHP fiber has by default. `json_decode()` has
/// such a limit as well: it depends on the document, but starts at about 2500 levels.
const MAX_DEPTH: usize = 2048;

/// Why a document can't be decoded, with the codes that `JsonException` uses for it
#[derive(Clone, Copy, PartialEq)]
enum Reason {
    /// `JSON_ERROR_DEPTH`
    Depth = 1,
    /// `JSON_ERROR_SYNTAX`
    Syntax = 4,
    /// `JSON_ERROR_INVALID_PROPERTY_NAME`
    InvalidPropertyName = 9,
}

/// Whether the error is that the document ends too early
fn is_eof(code: ErrorCode) -> bool {
    matches!(
        code,
        ErrorCode::EofParsingArray
            | ErrorCode::EofParsingBool
            | ErrorCode::EofParsingComment
            | ErrorCode::EofParsingEscapeSequence
            | ErrorCode::EofParsingIdentifier
            | ErrorCode::EofParsingNull
            | ErrorCode::EofParsingNumber
            | ErrorCode::EofParsingObject
            | ErrorCode::EofParsingString
            | ErrorCode::EofParsingValue
    )
}

/// Returns the class entry of `JsonException`
fn json_exception() -> &'static ClassEntry {
    let name = "JsonException";

    // `ClassEntry::try_find()` only works during a request, but classes are registered before.
    // SAFETY: The class table exists as soon as PHP loads extensions, and the json extension is
    // built into PHP, so its classes are never freed before ours.
    unsafe {
        let class_table = (*ext_php_rs_compiler_globals()).class_table;

        zend_hash_str_find_ptr_lc(class_table, name.as_ptr().cast(), name.len())
            .cast::<ClassEntry>()
            .as_ref()
    }
    .expect("JsonException should be registered before this extension")
}

/// Thrown if a document can't be decoded
///
/// The codes are the same as those of `JsonException`, like `JSON_ERROR_SYNTAX`.
#[php_class]
#[php(extends(ce = json_exception, stub = "\\JsonException"))]
#[php(no_constructor)]
#[derive(Default)]
pub struct Json5Exception {
    line_number: Option<i64>,
    column: Option<i64>,
}

#[php_impl]
impl Json5Exception {
    /// Returns the line of the document the error is in, starting at 1
    ///
    /// Not to be confused with `getLine()`, which returns the line of the PHP file.
    pub fn get_line_number(&self) -> Option<i64> {
        self.line_number
    }

    /// Returns the column the error is in, starting at 1
    ///
    /// Counted in Unicode characters, not in bytes.
    pub fn get_column(&self) -> Option<i64> {
        self.column
    }
}

impl Json5Exception {
    /// Creates the exception for an error in the document
    fn from_error(error: &json5::Error, reason: Reason, json5: &str) -> PhpResult<PhpException> {
        // For a document that ends too early, `json5` returns the start of the surrounding value or no
        // position at all, depending on where it ends
        let position = error
            .position()
            .filter(|_| !error.code().is_some_and(is_eof))
            .unwrap_or_else(|| Position::from_offset(json5.len(), json5));
        let details = match (reason, error.code()) {
            (Reason::Depth, _) => "Maximum stack depth exceeded".to_string(),
            (Reason::InvalidPropertyName, _) => "The decoded property name is invalid".to_string(),
            (Reason::Syntax, Some(code)) => format!("Syntax error: {code}"),
            // Rust's number parsers are the only other source of errors
            (Reason::Syntax, None) => "Syntax error: invalid number".to_string(),
        };
        let message = format!("{details} at {position}");
        let code = reason as i32;

        let exception = ZendClassObject::new(Self {
            line_number: i64::try_from(position.line + 1).ok(),
            column: i64::try_from(position.column + 1).ok(),
        });
        let object = ZendObject::from_class_object(exception);
        object.try_call_method("__construct", vec![&message, &code])?;

        Ok(PhpException::new(message, code, Self::get_metadata().ce())
            .with_object(object.into_zval(false)?))
    }
}

/// A bool argument that accepts any scalar, like a bool parameter in PHP's weak mode
pub struct WeakBool(bool);

impl<'a> FromZval<'a> for WeakBool {
    const TYPE: DataType = DataType::Bool;

    fn from_zval(zval: &'a Zval) -> Option<Self> {
        let zval = zval.dereference();

        zval.is_scalar().then(|| WeakBool(zval.coerce_to_bool()))
    }
}

/// Builds the PHP value for a JSON5 value
///
/// It's built directly while parsing. `serde_json::Value` can't represent all JSON5 values, like
/// `Infinity` and `NaN`.
#[derive(Clone, Copy)]
struct Decoder<'a> {
    /// Decode objects as associative arrays
    associative: bool,
    /// How many more levels of arrays and objects are allowed
    depth: usize,
    /// Set if decoding fails for another reason than a syntax error
    reason: &'a Cell<Reason>,
}

impl Decoder<'_> {
    /// Returns the decoder for the values in an array or object
    fn nested<E: Error>(self) -> Result<Self, E> {
        match self.depth.checked_sub(1) {
            Some(depth) => Ok(Self { depth, ..self }),
            None => {
                self.reason.set(Reason::Depth);

                Err(E::custom("Maximum stack depth exceeded"))
            }
        }
    }
}

impl<'de> DeserializeSeed<'de> for Decoder<'_> {
    type Value = Zval;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Zval, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Decoder<'_> {
    type Value = Zval;

    fn expecting(&self, formatter: &mut Formatter) -> fmt::Result {
        formatter.write_str("a JSON5 value")
    }

    fn visit_unit<E: Error>(self) -> Result<Zval, E> {
        Ok(Zval::null())
    }

    fn visit_bool<E: Error>(self, value: bool) -> Result<Zval, E> {
        let mut zv = Zval::new();
        zv.set_bool(value);

        Ok(zv)
    }

    fn visit_i64<E: Error>(self, value: i64) -> Result<Zval, E> {
        let mut zv = Zval::new();
        zv.set_long(value);

        Ok(zv)
    }

    fn visit_u64<E: Error>(self, value: u64) -> Result<Zval, E> {
        match i64::try_from(value) {
            Ok(value) => self.visit_i64(value),
            // Too big for a PHP integer. The parser does the same from 2^64 on.
            Err(_) => self.visit_f64(value as f64),
        }
    }

    fn visit_f64<E: Error>(self, value: f64) -> Result<Zval, E> {
        let mut zv = Zval::new();
        zv.set_double(value);

        Ok(zv)
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<Zval, E> {
        let mut zv = Zval::new();
        zv.set_string(value, false).map_err(E::custom)?;

        Ok(zv)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Zval, A::Error> {
        let nested = self.nested()?;
        let mut ht = ZendHashTable::new();

        while let Some(value) = seq.next_element_seed(nested)? {
            ht.push(value).map_err(A::Error::custom)?;
        }

        let mut zv = Zval::new();
        zv.set_hashtable(ht);

        Ok(zv)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Zval, A::Error> {
        let nested = self.nested()?;
        let mut zv = Zval::new();

        if self.associative {
            let mut ht = ZendHashTable::new();

            while let Some((key, value)) = map.next_entry_seed(PhantomData::<String>, nested)? {
                ht.insert(key.as_str(), value).map_err(A::Error::custom)?;
            }

            zv.set_hashtable(ht);
        } else {
            let mut obj = ZendObject::new_stdclass();

            let name = PropertyName {
                reason: self.reason,
            };

            while let Some((key, value)) = map.next_entry_seed(name, nested)? {
                obj.set_property(&key, value).map_err(A::Error::custom)?;
            }

            zv.set_object(&mut obj);
        }

        Ok(zv)
    }
}

/// Decodes an object key to the name of a property
///
/// PHP doesn't allow names that start with a null byte, as it uses them for private and protected
/// properties.
#[derive(Clone, Copy)]
struct PropertyName<'a> {
    /// Set if the name is invalid
    reason: &'a Cell<Reason>,
}

impl<'de> DeserializeSeed<'de> for PropertyName<'_> {
    type Value = String;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<String, D::Error> {
        deserializer.deserialize_string(self)
    }
}

impl Visitor<'_> for PropertyName<'_> {
    type Value = String;

    fn expecting(&self, formatter: &mut Formatter) -> fmt::Result {
        formatter.write_str("a property name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<String, E> {
        self.visit_string(name.to_owned())
    }

    fn visit_string<E: Error>(self, name: String) -> Result<String, E> {
        if name.starts_with('\0') {
            self.reason.set(Reason::InvalidPropertyName);

            return Err(E::custom("The decoded property name is invalid"));
        }

        Ok(name)
    }
}

/// Accepts no value at all, to check that nothing follows the document
struct NoValue;

impl Visitor<'_> for NoValue {
    type Value = Infallible;

    fn expecting(&self, formatter: &mut Formatter) -> fmt::Result {
        formatter.write_str("the end of the document")
    }
}

/// Parses a JSON5 document
///
/// Does the same as `json5::from_str()`, which can't pass any options to the values.
fn parse(json5: &str, decoder: Decoder) -> Result<Zval, json5::Error> {
    let mut deserializer = json5::Deserializer::from_str(json5);
    let value = decoder.deserialize(&mut deserializer)?;

    // Fails either way, but with this code only if there's nothing left to parse
    let Err(err) = deserializer.deserialize_any(NoValue);

    match (err.code(), err.position()) {
        (Some(ErrorCode::EofParsingValue), _) => Ok(value),
        // Another value, or something that can't be one
        (None | Some(ErrorCode::ExpectedValue), Some(position)) => Err(json5::Error::new_at(
            position,
            ErrorCode::TrailingCharacters,
        )),
        _ => Err(err),
    }
}

/// The exception for a `$depth` that's out of range
fn depth_error(expected: &str) -> PhpException {
    PhpException::new(
        format!("json5_decode(): Argument #3 ($depth) must be {expected}"),
        0,
        ce::value_error(),
    )
}

/// Decodes a JSON5 string
///
/// @param string    $json5       The JSON5 string being decoded.
/// @param bool|null $associative When <b>TRUE</b>, returned objects will be converted into associative arrays.
/// @param int       $depth       Maximum nesting depth of the structure being decoded. The value must be greater than 0,
///                               and less than or equal to 2147483647. Values above 2048 have no further effect.
///
/// @return mixed The value encoded in JSON5 in appropriate PHP type. Values true, false and null are returned as
///               <b>TRUE</b>, <b>FALSE</b> and <b>NULL</b> respectively.
///
/// @throws Json5Exception If the JSON5 cannot be decoded.
#[php_function]
#[php(name = "json5_decode", defaults(depth = 512))]
pub fn json5_decode(json5: String, associative: Option<WeakBool>, depth: i64) -> PhpResult<Zval> {
    if depth <= 0 {
        return Err(depth_error("greater than 0"));
    }

    if depth > i64::from(i32::MAX) {
        return Err(depth_error("less than or equal to 2147483647"));
    }

    let reason = Cell::new(Reason::Syntax);
    let decoder = Decoder {
        associative: associative.is_some_and(|b| b.0),
        // Like with json_decode(), the innermost value counts as a level, too
        depth: MAX_DEPTH.min(depth as usize) - 1,
        reason: &reason,
    };

    parse(&json5, decoder).map_err(|err| {
        Json5Exception::from_error(&err, reason.get(), &json5).unwrap_or_else(|err| err)
    })
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .class::<Json5Exception>()
        .function(wrap_function!(json5_decode))
}
