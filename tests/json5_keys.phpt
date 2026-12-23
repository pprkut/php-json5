--TEST--
Test json5_decode() with unquoted, single-quoted and escaped keys
--FILE--
<?php
$json5 = <<<'END'
{
    unquoted: 1,
    $dollar: 2,
    _underscore: 3,
    digits123: 4,
    'single-quoted key': 5,
    "double-quoted key": 6,
    ünïcödé: 7,
    \u0065scaped: 8,
    'esc\x61ped\u0020too': 9,
    null: 10,
    true: 11,
    Infinity: 12,
    NaN: 13,
    if: 14,
    '10': 15,
    '': 16,
}
END;

var_dump(json5_decode($json5));
var_dump(json5_decode($json5, true));

echo "The last one of duplicate keys wins\n";
var_dump(json5_decode("{a: 1, 'a': 2, \\u0061: 3}"));

?>
--EXPECTF--
object(stdClass)#%d (16) {
  ["unquoted"]=>
  int(1)
  ["$dollar"]=>
  int(2)
  ["_underscore"]=>
  int(3)
  ["digits123"]=>
  int(4)
  ["single-quoted key"]=>
  int(5)
  ["double-quoted key"]=>
  int(6)
  ["ünïcödé"]=>
  int(7)
  ["escaped"]=>
  int(8)
  ["escaped too"]=>
  int(9)
  ["null"]=>
  int(10)
  ["true"]=>
  int(11)
  ["Infinity"]=>
  int(12)
  ["NaN"]=>
  int(13)
  ["if"]=>
  int(14)
  ["10"]=>
  int(15)
  [""]=>
  int(16)
}
array(16) {
  ["unquoted"]=>
  int(1)
  ["$dollar"]=>
  int(2)
  ["_underscore"]=>
  int(3)
  ["digits123"]=>
  int(4)
  ["single-quoted key"]=>
  int(5)
  ["double-quoted key"]=>
  int(6)
  ["ünïcödé"]=>
  int(7)
  ["escaped"]=>
  int(8)
  ["escaped too"]=>
  int(9)
  ["null"]=>
  int(10)
  ["true"]=>
  int(11)
  ["Infinity"]=>
  int(12)
  ["NaN"]=>
  int(13)
  ["if"]=>
  int(14)
  [10]=>
  int(15)
  [""]=>
  int(16)
}
The last one of duplicate keys wins
object(stdClass)#%d (1) {
  ["a"]=>
  int(3)
}
