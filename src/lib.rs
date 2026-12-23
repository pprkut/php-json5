// SPDX-FileCopyrightText: Copyright 2023 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

#![cfg_attr(windows, feature(abi_vectorcall))]
use ext_php_rs::convert::FromZval;
use ext_php_rs::exception::PhpResult;
use ext_php_rs::flags::DataType;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendHashTable, ZendObject, Zval};
use ext_php_rs::zend::ce;
use json5::ErrorCode;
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
    /// Set if the document has more levels than that
    depth_exceeded: &'a Cell<bool>,
}

impl Decoder<'_> {
    /// Returns the decoder for the values in an array or object
    fn nested<E: Error>(self) -> Result<Self, E> {
        match self.depth.checked_sub(1) {
            Some(depth) => Ok(Self { depth, ..self }),
            None => {
                self.depth_exceeded.set(true);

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

            while let Some((key, value)) = map.next_entry_seed(PhantomData::<String>, nested)? {
                obj.set_property(&key, value).map_err(A::Error::custom)?;
            }

            zv.set_object(&mut obj);
        }

        Ok(zv)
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

    match err.code() {
        Some(ErrorCode::EofParsingValue) => Ok(value),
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
/// @return mixed The value encoded in JSON5 in appropriate PHP type. Values true, false and null (case-insensitive)
///               are returned as <b>TRUE</b>, <b>FALSE</b> and <b>NULL</b> respectively. <b>NULL<b> is returned if
///               the JSON5 cannot be decoded.
#[php_function]
#[php(name = "json5_decode", defaults(depth = 512))]
pub fn json5_decode(json5: String, associative: Option<WeakBool>, depth: i64) -> PhpResult<Zval> {
    if depth <= 0 {
        return Err(depth_error("greater than 0"));
    }

    if depth > i64::from(i32::MAX) {
        return Err(depth_error("less than or equal to 2147483647"));
    }

    let depth_exceeded = Cell::new(false);
    let decoder = Decoder {
        associative: associative.is_some_and(|b| b.0),
        // Like with json_decode(), the innermost value counts as a level, too
        depth: MAX_DEPTH.min(depth as usize) - 1,
        depth_exceeded: &depth_exceeded,
    };

    parse(&json5, decoder).map_err(|_| {
        if depth_exceeded.get() {
            "Maximum stack depth exceeded".into()
        } else {
            "Syntax error".into()
        }
    })
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module.function(wrap_function!(json5_decode))
}
