--TEST--
Test json5_decode() with numbers that are too big for an integer or a float
--SKIPIF--
<?php
if (PHP_INT_SIZE != 8) die("skip this test is for 64bit platform only");
?>
--INI--
serialize_precision=-1
--FILE--
<?php
$numbers = [
    // Around the largest and the smallest integer
    '9223372036854775807',
    '9223372036854775808',
    '-9223372036854775808',
    '-9223372036854775809',
    // Around 2^64
    '18446744073709551615',
    '18446744073709551616',
    // Around the largest and the smallest float
    '1.7976931348623157e308',
    '1e999',
    '-1e999',
];

foreach ($numbers as $number) {
    echo $number, ' ';
    var_dump(json5_decode($number));

    if (json5_decode($number) !== json_decode($number)) {
        echo "Differs from json_decode()\n";
    }
}

echo "Hexadecimal\n";
var_dump(json5_decode('0x8000000000000000'));
var_dump(json5_decode('-0x8000000000000001'));
var_dump(json5_decode('0xFFFFFFFFFFFFFFFF'));
var_dump(json5_decode('0x10000000000000000'));

echo "Nested\n";
var_dump(json5_decode('{a: [9223372036854775808, 1e999]}', true));

?>
--EXPECT--
9223372036854775807 int(9223372036854775807)
9223372036854775808 float(9.223372036854776E+18)
-9223372036854775808 int(-9223372036854775808)
-9223372036854775809 float(-9.223372036854776E+18)
18446744073709551615 float(1.8446744073709552E+19)
18446744073709551616 float(1.8446744073709552E+19)
1.7976931348623157e308 float(1.7976931348623157E+308)
1e999 float(INF)
-1e999 float(-INF)
Hexadecimal
float(9.223372036854776E+18)
float(-9.223372036854776E+18)
float(1.8446744073709552E+19)
float(1.8446744073709552E+19)
Nested
array(1) {
  ["a"]=>
  array(2) {
    [0]=>
    float(9.223372036854776E+18)
    [1]=>
    float(INF)
  }
}
