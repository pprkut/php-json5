// SPDX-FileCopyrightText: Copyright 2023 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

#![cfg_attr(windows, feature(abi_vectorcall))]
use ext_php_rs::convert::FromZval;
use ext_php_rs::exception::PhpResult;
use ext_php_rs::flags::DataType;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendHashTable, ZendObject, Zval};
use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::fmt::{self, Formatter};

/// A bool argument that accepts any scalar, like a bool parameter in PHP's weak mode
pub struct WeakBool(bool);

impl<'a> FromZval<'a> for WeakBool {
    const TYPE: DataType = DataType::Bool;

    fn from_zval(zval: &'a Zval) -> Option<Self> {
        let zval = zval.dereference();

        zval.is_scalar().then(|| WeakBool(zval.coerce_to_bool()))
    }
}

/// The PHP value for a JSON5 value, with objects as associative arrays if `ASSOCIATIVE` is set
///
/// It's built directly while parsing. `serde_json::Value` can't represent all JSON5 values, like
/// `Infinity` and `NaN`.
struct Decoded<const ASSOCIATIVE: bool>(Zval);

impl<'de, const ASSOCIATIVE: bool> Deserialize<'de> for Decoded<ASSOCIATIVE> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer
            .deserialize_any(ZvalVisitor::<ASSOCIATIVE>)
            .map(Decoded)
    }
}

struct ZvalVisitor<const ASSOCIATIVE: bool>;

impl<'de, const ASSOCIATIVE: bool> Visitor<'de> for ZvalVisitor<ASSOCIATIVE> {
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
        let mut ht = ZendHashTable::new();

        while let Some(Decoded::<ASSOCIATIVE>(value)) = seq.next_element()? {
            ht.push(value).map_err(A::Error::custom)?;
        }

        let mut zv = Zval::new();
        zv.set_hashtable(ht);

        Ok(zv)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Zval, A::Error> {
        let mut zv = Zval::new();

        if ASSOCIATIVE {
            let mut ht = ZendHashTable::new();

            while let Some((key, Decoded::<ASSOCIATIVE>(value))) = map.next_entry::<String, _>()? {
                ht.insert(key.as_str(), value).map_err(A::Error::custom)?;
            }

            zv.set_hashtable(ht);
        } else {
            let mut obj = ZendObject::new_stdclass();

            while let Some((key, Decoded::<ASSOCIATIVE>(value))) = map.next_entry::<String, _>()? {
                obj.set_property(&key, value).map_err(A::Error::custom)?;
            }

            zv.set_object(&mut obj);
        }

        Ok(zv)
    }
}

/// Decodes a JSON5 string
///
/// @param string    $json5       The JSON5 string being decoded.
/// @param bool|null $associative When <b>TRUE</b>, returned objects will be converted into associative arrays.
///
/// @return mixed The value encoded in JSON5 in appropriate PHP type. Values true, false and null (case-insensitive)
///               are returned as <b>TRUE</b>, <b>FALSE</b> and <b>NULL</b> respectively. <b>NULL<b> is returned if
///               the JSON5 cannot be decoded.
#[php_function]
#[php(name = "json5_decode")]
pub fn json5_decode(json5: String, associative: Option<WeakBool>) -> PhpResult<Zval> {
    let decoded = if associative.is_some_and(|b| b.0) {
        json5::from_str::<Decoded<true>>(&json5).map(|decoded| decoded.0)
    } else {
        json5::from_str::<Decoded<false>>(&json5).map(|decoded| decoded.0)
    };

    Ok(decoded.map_err(|_| "Syntax error")?)
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module.function(wrap_function!(json5_decode))
}
