--TEST--
Test json5_decode() with comments and JSON5's additional whitespace
--FILE--
<?php
$json5 = <<<'END'
// Before the value
{
    /* A block comment
     * with several lines **/
    a /* before the colon */ : /* after it */ 1, // After the comma
    b: [ /* in an empty array */ ],
    c: [
        1, /* between elements */ 2 // Before the bracket
    ],
    // Not a comment
    d: "// d /* d */",
    'e // e': '/* e',
} /**/ // At the end
END;

var_dump(json5_decode($json5, true));

echo "Line ends\n";
var_dump(json5_decode("// LF\n1"));
var_dump(json5_decode("// CR\r2"));
var_dump(json5_decode("// CR LF\r\n3"));
var_dump(json5_decode("// Line separator\u{2028}4"));
var_dump(json5_decode("// Paragraph separator\u{2029}5"));

echo "Whitespace\n";
// Vertical tab, form feed, no-break space, byte order mark, line and paragraph
// separator, em space
var_dump(json5_decode("\v[\f1\u{A0},\u{FEFF}2\u{2028},\u{2029}3\u{2003}]", true) === [1, 2, 3]);

?>
--EXPECT--
array(5) {
  ["a"]=>
  int(1)
  ["b"]=>
  array(0) {
  }
  ["c"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["d"]=>
  string(12) "// d /* d */"
  ["e // e"]=>
  string(4) "/* e"
}
Line ends
int(1)
int(2)
int(3)
int(4)
int(5)
Whitespace
bool(true)
