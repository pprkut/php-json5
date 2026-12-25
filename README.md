# php-json5

A PHP extension that adds `json5_decode()`, which decodes [JSON5](https://json5.org) like
`json_decode()` decodes JSON. It's written in Rust, using
[ext-php-rs](https://github.com/extphprs/ext-php-rs) and the [json5](https://crates.io/crates/json5)
crate.

## Requirements

- PHP 8.2 to 8.6. The tests run on all of them on Linux, and on the oldest and the newest one on
  Windows and macOS. Only 64-bit builds without thread safety are tested.
- PHP's json extension, which is always part of PHP

To build the extension, you also need:

- Rust 1.95 or later. On Windows, it has to be a nightly version.
- The development files of PHP, including `php-config`. Distributions often have a separate package
  for them, like `php-dev` on Debian and Ubuntu. On Windows, the build downloads them.
- Clang and its library (`clang` and `libclang-dev` on Debian and Ubuntu)

## Installation

There are no prebuilt binaries yet, so you have to build the extension yourself:

```sh
cargo build --release
```

It's built for the version of PHP that `php` and `php-config` in your `PATH` belong to, and only
works with that one. To build it for another one, set the environment variables `PHP` and
`PHP_CONFIG` to the paths of its executables.

Then, copy the library from `target/release/` to PHP's extension directory. The file name depends on
the operating system:

| Operating system | Library              | Name in the extension directory |
| ---------------- | -------------------- | ------------------------------- |
| Linux            | `libphp_json5.so`    | `json5.so`                      |
| macOS            | `libphp_json5.dylib` | `json5.so`                      |
| Windows          | `php_json5.dll`      | `php_json5.dll`                 |

For example, on Linux:

```sh
sudo install -D -m 644 target/release/libphp_json5.so "$(php-config --extension-dir)/json5.so"
```

Finally, enable the extension in your `php.ini`. `php --ini` shows where that is.

```ini
extension=json5
```

The extension is called `php-json5`, so you can check that PHP loads it like this:

```sh
php --ri php-json5
```

If you use a web server or PHP-FPM, restart it as well.

## Usage

```php
<?php

$json5 = <<<END
[
    // Just a list of values
    "string",
    1,
    10.13,
    true,
    null,
    // And now an object
    {
        value: 1,
    },
]
END;

var_dump(json5_decode($json5));
```

will output:

```
array(6) {
  [0]=>
  string(6) "string"
  [1]=>
  int(1)
  [2]=>
  float(10.13)
  [3]=>
  bool(true)
  [4]=>
  NULL
  [5]=>
  object(stdClass)#1 (1) {
    ["value"]=>
    int(1)
  }
}
```

`php-json5.stubs.php` describes the function and the exception in detail. IDEs and static analysers
can use it, too.

### Flags

`json5_decode()` has the same parameters as `json_decode()` and supports these flags:

- `JSON_OBJECT_AS_ARRAY` decodes objects as associative arrays, unless `$associative` is set
- `JSON_BIGINT_AS_STRING` decodes integers that are too big for a PHP integer as strings instead of
  floats. For hexadecimal numbers, the string has the decimal number.
- `JSON_INVALID_UTF8_IGNORE` and `JSON_INVALID_UTF8_SUBSTITUTE` ignore invalid UTF-8 characters in
  strings and comments, or replace them with U+FFFD

Other flags have no effect.

### Errors

If a document can't be decoded, `json5_decode()` throws a `Json5Exception`, which extends PHP's
`JsonException`. The line and column of the error are part of the message, and available with
`getLineNumber()` and `getColumn()`:

```php
try {
    json5_decode("{\n    a: 1\n    b: 2\n}");
} catch (Json5Exception $e) {
    echo $e->getMessage();    // Syntax error: expected comma at line 3 column 5
    echo $e->getLineNumber(); // 3
    echo $e->getColumn();     // 5
}
```

The code is one of these:

| Code                               | Reason                                                              |
| ---------------------------------- | ------------------------------------------------------------------- |
| `JSON_ERROR_DEPTH`                 | The document is nested too deeply, see `$depth`                      |
| `JSON_ERROR_SYNTAX`                | The document isn't valid JSON5                                      |
| `JSON_ERROR_UTF8`                  | The document isn't valid UTF-8                                      |
| `JSON_ERROR_INVALID_PROPERTY_NAME` | A key starts with a null byte, which isn't possible in a PHP object |

Invalid arguments throw a `TypeError` or `ValueError`, like for any other function.

## Differences with `json_decode()`

- Errors always throw an exception, whether `JSON_THROW_ON_ERROR` is set or not.
  `json_last_error()` isn't affected.
- `JSON_ERROR_SYNTAX` covers errors that have a code of their own in `json_decode()`, like
  `JSON_ERROR_CTRL_CHAR` and `JSON_ERROR_UTF16`
- `-0` is decoded as a float (`-0.0`) instead of an integer
- Hexadecimal numbers that don't fit into a 128-bit integer result in an error. Other integers that
  are too big for a PHP integer are converted to a float, or a string with
  `JSON_BIGINT_AS_STRING`, like in `json_decode()`.
- Arrays and objects can't be nested more than 2047 levels deep, however high `$depth` is.
  `json_decode()` has such a limit as well, but a higher one.

## Performance

The time it takes to decode a document into objects, compared with `json_decode()` and the userspace
decoders [colinodell/json5](https://packagist.org/packages/colinodell/json5) 3.1.1 and
[serafim/json5](https://packagist.org/packages/serafim/json5) 1.0.0:

| Document                 | `json_decode()` | `json5_decode()` | colinodell/json5 | serafim/json5 |
| ------------------------ | --------------: | ---------------: | ---------------: | ------------: |
| Small JSON (0.4 kB)      |          3.0 µs |           4.2 µs |           3.1 µs |      614.2 µs |
| Large JSON (989.5 kB)    |          6.6 ms |           8.3 ms |           6.7 ms |    1,575.2 ms |
| Small JSON5 (0.9 kB)     |               – |           6.2 µs |         124.6 µs |      826.7 µs |
| Large JSON5 (2,026.7 kB) |               – |          14.0 ms |         287.1 ms |    2,585.1 ms |

colinodell/json5 tries `json_decode()` first, so it's as fast for plain JSON. The JSON5 documents have
the same data as the JSON ones, but with comments, indentation, unquoted keys and hexadecimal
numbers.

This was measured with PHP 8.3 on a virtual machine with an Intel Xeon processor at 2.1 GHz, without
JIT. To run the benchmark yourself, use a release build and [Composer](https://getcomposer.org):

```sh
cargo build --release
composer install --working-dir=benchmark
php -d extension="$PWD/target/release/libphp_json5.so" benchmark/run.php
```
