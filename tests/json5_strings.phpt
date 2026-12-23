--TEST--
Test json5_decode() with single quotes, escape sequences and line continuations
--FILE--
<?php
echo "Quotes\n";
var_dump(json5_decode(<<<'END'
[
    'single',
    'with "double" quotes',
    "with 'single' quotes",
    'escaped \'single\' quotes',
    "escaped \"double\" quotes",
    '',
]
END));

echo "Escape sequences\n";
var_dump(json5_decode('"\b\f\n\r\t\v\0\\\\\/"') === "\x08\f\n\r\t\v\0\\/");
var_dump(json5_decode('"\x41\xe9"') === 'Aé');
var_dump(json5_decode('"\u00e9\u20AC\uD83D\uDE00"') === 'é€😀');
// Any other character stands for itself
var_dump(json5_decode('"\a\q\-\é"') === 'aq-é');

echo "Line continuations\n";
var_dump(json5_decode("'a\\\nb'"));
var_dump(json5_decode("'a\\\rb'"));
var_dump(json5_decode("'a\\\r\nb'"));
var_dump(json5_decode("'a\\\u{2028}b'"));
var_dump(json5_decode("'a\\\u{2029}b'"));
var_dump(json5_decode("'a\\n\\\n  b'"));

echo "Unescaped characters\n";
var_dump(json5_decode("'a\tb'") === "a\tb");
var_dump(json5_decode("'a\u{2028}b\u{2029}c'") === "a\u{2028}b\u{2029}c");

?>
--EXPECT--
Quotes
array(6) {
  [0]=>
  string(6) "single"
  [1]=>
  string(20) "with "double" quotes"
  [2]=>
  string(20) "with 'single' quotes"
  [3]=>
  string(23) "escaped 'single' quotes"
  [4]=>
  string(23) "escaped "double" quotes"
  [5]=>
  string(0) ""
}
Escape sequences
bool(true)
bool(true)
bool(true)
bool(true)
Line continuations
string(2) "ab"
string(2) "ab"
string(2) "ab"
string(2) "ab"
string(2) "ab"
string(5) "a
  b"
Unescaped characters
bool(true)
bool(true)
