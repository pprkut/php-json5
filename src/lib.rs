// SPDX-FileCopyrightText: Copyright 2023 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

#![cfg_attr(windows, feature(abi_vectorcall))]

mod document;

use document::{quote_big_integers, remove_from_strings, substitute_invalid_utf8};
use ext_php_rs::args::Arg;
use ext_php_rs::boxed::ZBox;
use ext_php_rs::builders::FunctionBuilder;
use ext_php_rs::class::RegisteredClass;
use ext_php_rs::convert::IntoZval;
use ext_php_rs::exception::PhpResult;
use ext_php_rs::ffi::{
    ext_php_rs_compiler_globals, zend_hash_str_find_ptr_lc, zend_hash_str_update,
};
use ext_php_rs::flags::DataType;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendClassObject, ZendHashTable, ZendLong, ZendObject, Zval};
use ext_php_rs::zend::{ce, run_handler, ClassEntry, ExecuteData};
use json5::{ErrorCode, Position};
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::borrow::Cow;
use std::cell::Cell;
use std::convert::Infallible;
use std::ffi::{c_char, c_int};
use std::fmt::{self, Formatter};
use std::mem::ManuallyDrop;
use std::panic::AssertUnwindSafe;
use std::str::{self, Utf8Error};
use std::{ptr, slice};

/// The highest depth that has an effect, however high `$depth` is
///
/// Parsing is recursive, so without a limit, deeply nested documents overflow the stack. In a release
/// build, this many levels fit into the 2 MB that a PHP fiber has by default. `json_decode()` has
/// such a limit as well: it depends on the document, but starts at about 2500 levels.
const MAX_DEPTH: usize = 2048;

// The flags of `json_decode()` that make sense for JSON5
const JSON_OBJECT_AS_ARRAY: i64 = 1 << 0;
const JSON_BIGINT_AS_STRING: i64 = 1 << 1;
const JSON_INVALID_UTF8_IGNORE: i64 = 1 << 20;
const JSON_INVALID_UTF8_SUBSTITUTE: i64 = 1 << 21;

/// Why a document can't be decoded, with the codes that `JsonException` uses for it
#[derive(Clone, Copy, PartialEq)]
enum Reason {
    /// `JSON_ERROR_DEPTH`
    Depth = 1,
    /// `JSON_ERROR_SYNTAX`
    Syntax = 4,
    /// `JSON_ERROR_UTF8`
    Utf8 = 5,
    /// `JSON_ERROR_INVALID_PROPERTY_NAME`
    InvalidPropertyName = 9,
}

impl Reason {
    /// The same messages that `JsonException` has
    fn message(self) -> &'static str {
        match self {
            Self::Depth => "Maximum stack depth exceeded",
            Self::Syntax => "Syntax error",
            Self::Utf8 => "Malformed UTF-8 characters, possibly incorrectly encoded",
            Self::InvalidPropertyName => "The decoded property name is invalid",
        }
    }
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
    fn from_error(error: &json5::Error, reason: Reason, json5: &str) -> PhpException {
        // For a document that ends too early, `json5` returns the start of the surrounding value or no
        // position at all, depending on where it ends
        let position = error
            .position()
            .filter(|_| !error.code().is_some_and(is_eof))
            .unwrap_or_else(|| Position::from_offset(json5.len(), json5));
        let details = match (reason, error.code()) {
            (Reason::Syntax, Some(code)) => format!(": {code}"),
            // Rust's number parsers are the only other source of errors
            (Reason::Syntax, None) => ": invalid number".to_string(),
            _ => String::new(),
        };

        Self::create(reason, &details, position)
    }

    /// Creates the exception for a document that isn't valid UTF-8
    fn from_utf8_error(error: Utf8Error, json5: &[u8]) -> PhpException {
        let valid = String::from_utf8_lossy(&json5[..error.valid_up_to()]);

        Self::create(Reason::Utf8, "", Position::from_offset(valid.len(), &valid))
    }

    fn create(reason: Reason, details: &str, position: Position) -> PhpException {
        let message = format!("{}{details} at {position}", reason.message());
        let code = reason as i32;

        let exception = ZendClassObject::new(Self {
            line_number: i64::try_from(position.line + 1).ok(),
            column: i64::try_from(position.column + 1).ok(),
        });
        let object = ZendObject::from_class_object(exception);

        match object
            .try_call_method("__construct", vec![&message, &code])
            .and_then(|_| object.into_zval(false))
        {
            Ok(object) => {
                PhpException::new(message, code, Self::get_metadata().ce()).with_object(object)
            }
            Err(err) => err.into(),
        }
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
    /// Set if the document has integers that are too big for PHP
    has_big_integers: &'a Cell<bool>,
}

impl Decoder<'_> {
    /// Returns the decoder for the values in an array or object
    fn nested<E: Error>(self) -> Result<Self, E> {
        match self.depth.checked_sub(1) {
            Some(depth) => Ok(Self { depth, ..self }),
            None => {
                self.reason.set(Reason::Depth);

                Err(E::custom(Reason::Depth.message()))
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
        // Might as well be a float, but then there's just nothing to do
        if value.abs() >= i64::MAX as f64 {
            self.has_big_integers.set(true);
        }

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
        let key = Key { decoder: self };
        let mut zv = Zval::new();

        if self.associative {
            let mut ht = ZendHashTable::new();

            while let Some((key, value)) = map.next_entry_seed(key, nested)? {
                ht.insert(&*key, value).map_err(A::Error::custom)?;
            }

            zv.set_hashtable(ht);
        } else {
            let mut object = ZendObject::new_stdclass();
            let mut properties = ZendHashTable::new();

            while let Some((key, value)) = map.next_entry_seed(key, nested)? {
                insert_property(&mut properties, &key, value);
            }

            set_properties(&mut object, properties);
            zv.set_object(&mut object);
        }

        Ok(zv)
    }
}

/// Adds a property to the ones for `set_properties()`
///
/// Other than `ZendHashTable::insert()`, it doesn't turn numeric strings into integers, which aren't
/// valid as the name of a property.
fn insert_property(properties: &mut ZendHashTable, name: &str, value: Zval) {
    // The array takes over the reference to the value
    let mut value = ManuallyDrop::new(value);

    // SAFETY: The name is only read, up to its length. The value is copied to the array.
    unsafe {
        zend_hash_str_update(
            properties,
            name.as_ptr().cast(),
            name.len(),
            &raw mut *value,
        );
    }
}

/// Sets all properties of a new `stdClass` object
///
/// It's what PHP does to cast an array to an object. That's faster than setting one property after the
/// other, which has to consider visibility, hooks and the like.
fn set_properties(object: &mut ZendObject, properties: ZBox<ZendHashTable>) {
    // As `stdClass` doesn't declare any properties, a new object has no array for them yet, and may
    // stay without one
    if !properties.is_empty() {
        object.properties = properties.into_raw();
    }
}

/// Decodes the key of an object
#[derive(Clone, Copy)]
struct Key<'a> {
    /// The decoder of the object
    decoder: Decoder<'a>,
}

impl Key<'_> {
    /// Returns an error if the key isn't possible
    ///
    /// PHP doesn't allow names of properties that start with a null byte, as it uses them for private
    /// and protected properties.
    fn check<'de, E: Error>(self, key: Cow<'de, str>) -> Result<Cow<'de, str>, E> {
        if !self.decoder.associative && key.starts_with('\0') {
            self.decoder.reason.set(Reason::InvalidPropertyName);

            return Err(E::custom(Reason::InvalidPropertyName.message()));
        }

        Ok(key)
    }
}

impl<'de> DeserializeSeed<'de> for Key<'_> {
    type Value = Cow<'de, str>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for Key<'_> {
    type Value = Cow<'de, str>;

    fn expecting(&self, formatter: &mut Formatter) -> fmt::Result {
        formatter.write_str("a key")
    }

    fn visit_borrowed_str<E: Error>(self, key: &'de str) -> Result<Self::Value, E> {
        self.check(Cow::Borrowed(key))
    }

    fn visit_str<E: Error>(self, key: &str) -> Result<Self::Value, E> {
        self.visit_string(key.to_owned())
    }

    fn visit_string<E: Error>(self, key: String) -> Result<Self::Value, E> {
        self.check(Cow::Owned(key))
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

/// How to decode a document
struct Options {
    associative: bool,
    depth: usize,
    big_integers_as_strings: bool,
}

/// Decodes a document
fn decode(json5: &str, options: &Options) -> PhpResult<Zval> {
    let reason = Cell::new(Reason::Syntax);
    let has_big_integers = Cell::new(false);
    let decoder = Decoder {
        associative: options.associative,
        // Like with json_decode(), the innermost value counts as a level, too
        depth: options.depth - 1,
        reason: &reason,
        has_big_integers: &has_big_integers,
    };
    let from_error = |err| Json5Exception::from_error(&err, reason.get(), json5);

    let value = parse(json5, decoder).map_err(from_error)?;

    // The parser doesn't provide the original number, so replace it in the document. That's only
    // possible with a valid one, so there can't be any errors that aren't in the original document.
    if options.big_integers_as_strings && has_big_integers.get() {
        return parse(&quote_big_integers(json5), decoder).map_err(from_error);
    }

    Ok(value)
}

/// The arguments of `json5_decode()`
struct Arguments<'a> {
    json5: &'a [u8],
    associative: Option<bool>,
    depth: i64,
    flags: i64,
}

impl<'a> Arguments<'a> {
    /// Returns `None` if PHP has thrown an exception, because the arguments are invalid
    ///
    /// Uses PHP's own function instead of the one from ext-php-rs, which only accepts values that
    /// have the right type already. This way, they are converted like for any other function,
    /// depending on `strict_types`.
    fn parse(ex: &'a ExecuteData) -> Option<Self> {
        extern "C" {
            fn zend_parse_parameters(num_args: u32, type_spec: *const c_char, ...) -> c_int;
        }

        let mut json5: *const c_char = ptr::null();
        let mut json5_len: usize = 0;
        let mut associative = false;
        let mut associative_is_null = true;
        let mut depth: ZendLong = 512;
        let mut flags: ZendLong = 0;

        // SAFETY: The pointers match the types that the specification asks for: a string and its
        // length, a nullable bool and two integers. PHP keeps the string alive as long as the
        // arguments, which belong to the call that `ex` stands for.
        let json5 = unsafe {
            let result = zend_parse_parameters(
                ex.This.u2.num_args,
                c"s|b!ll".as_ptr(),
                &raw mut json5,
                &raw mut json5_len,
                &raw mut associative,
                &raw mut associative_is_null,
                &raw mut depth,
                &raw mut flags,
            );

            if result != 0 {
                return None;
            }

            slice::from_raw_parts(json5.cast(), json5_len)
        };

        Some(Self {
            json5,
            associative: (!associative_is_null).then_some(associative),
            depth,
            flags,
        })
    }
}

/// Does what `json5_decode()` is supposed to do
fn call(arguments: &Arguments) -> PhpResult<Zval> {
    if arguments.depth <= 0 {
        return Err(depth_error("greater than 0"));
    }

    if arguments.depth > i64::from(i32::MAX) {
        return Err(depth_error("less than or equal to 2147483647"));
    }

    let options = Options {
        // Like with json_decode(), the parameter takes precedence over the flag
        associative: arguments
            .associative
            .unwrap_or(arguments.flags & JSON_OBJECT_AS_ARRAY != 0),
        depth: MAX_DEPTH.min(arguments.depth as usize),
        big_integers_as_strings: arguments.flags & JSON_BIGINT_AS_STRING != 0,
    };

    let err = match str::from_utf8(arguments.json5) {
        Ok(json5) => return decode(json5, &options),
        Err(err) => err,
    };

    if arguments.flags & (JSON_INVALID_UTF8_IGNORE | JSON_INVALID_UTF8_SUBSTITUTE) == 0 {
        return Err(Json5Exception::from_utf8_error(err, arguments.json5));
    }

    let (json5, invalid) = substitute_invalid_utf8(arguments.json5);
    let value = decode(&json5, &options)?;

    if arguments.flags & JSON_INVALID_UTF8_SUBSTITUTE != 0 {
        return Ok(value);
    }

    // Now that the document is known to be valid, the characters can be removed. Outside of strings,
    // they can only be in comments.
    decode(&remove_from_strings(&json5, &invalid), &options)
}

zend_fastcall! {
    /// The function that PHP calls for `json5_decode()`
    extern fn json5_decode(ex: &mut ExecuteData, retval: &mut Zval) {
        run_handler(AssertUnwindSafe(|| {
            let Some(arguments) = Arguments::parse(ex) else {
                return;
            };

            match call(&arguments) {
                Ok(value) => *retval = value,
                Err(exception) => exception.throw(),
            }
        }));
    }
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module.class::<Json5Exception>().function(
        FunctionBuilder::new("json5_decode", json5_decode)
            .arg(Arg::new("json5", DataType::String))
            .not_required()
            .arg(
                Arg::new("associative", DataType::Bool)
                    .allow_null()
                    .default("null"),
            )
            .arg(Arg::new("depth", DataType::Long).default("512"))
            .arg(Arg::new("flags", DataType::Long).default("0"))
            .returns(DataType::Mixed, false, false),
    )
}
