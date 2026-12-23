# php-json5

Use rust to implement a JSON5 parser for PHP.

## Building

```sh
$ cargo build --release
```

This will create a libphp_json5 library in `target/release/`. You can use it from there or move it to the directory containing your other PHP extensions.

## PHP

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
  [0] =>
  string(6) "string"
  [1] =>
  int(1)
  [2] =>
  double(10.13)
  [3] =>
  bool(true)
  [4] =>
  NULL
  [5] =>
  class stdClass#1 (1) {
    public $value =>
    int(1)
  }
}
```

## Errors

If a document can't be decoded, `json5_decode()` throws a `Json5Exception`, which extends PHP's
`JsonException` and has the same codes. The line and column of the error are part of the message, and
available with `getLineNumber()` and `getColumn()`:

```php
try {
    json5_decode("{\n    a: 1\n    b: 2\n}");
} catch (Json5Exception $e) {
    echo $e->getMessage();    // Syntax error: expected comma at line 3 column 5
    echo $e->getLineNumber(); // 3
    echo $e->getColumn();     // 5
}
```

## Differences with `json_decode()`

- Errors always throw an exception, as if `JSON_THROW_ON_ERROR` was set
- `-0` is decoded as a float (`-0.0`) instead of an integer
- Hexadecimal numbers that don't fit into a 128-bit integer result in an error. Other integers that
  are too big for a PHP integer are converted to a float, like in `json_decode()`.
- Arrays and objects can't be nested more than 2047 levels deep, however high `$depth` is.
  `json_decode()` has such a limit as well, but a higher one.
