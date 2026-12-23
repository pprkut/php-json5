--TEST--
Test json5_decode() with JSON_BIGINT_AS_STRING
--SKIPIF--
<?php
if (PHP_INT_SIZE != 8) die("skip this test is for 64bit platform only");
?>
--FILE--
<?php
function decode(string $json5): mixed {
    return json5_decode($json5, true, 512, JSON_BIGINT_AS_STRING);
}

echo "Decimal\n";
var_dump(decode('[9223372036854775807, 9223372036854775808, +9223372036854775808]'));
var_dump(decode('[-9223372036854775808, -9223372036854775809]'));

echo "Hexadecimal\n";
var_dump(decode('[0x7FFFFFFFFFFFFFFF, 0x8000000000000000, 0Xffffffffffffffffffffffffffffffff]'));
var_dump(decode('[-0x8000000000000000, -0x8000000000000001]'));

echo "Floats\n";
var_dump(decode('[1e20, 100000000000000000000.0, 100000000000000000000., Infinity, -Infinity, 1e999]'));

echo "Not a number\n";
$json5 = <<<'END'
{
    // 99999999999999999999 "
    /* 99999999999999999999 ' */
    a99999999999999999999: '99999999999999999999',
    '99999999999999999999': "\"99999999999999999999",
    "b": '\'99999999999999999999 // \
99999999999999999999',
    $: /**/99999999999999999999/**/, // The only one
}
END;
var_dump(decode($json5));

echo "Same as json_decode()\n";
$json = '{"a": [123456789012345678901234567890, {"b\\"1": -99999999999999999999 , "c": "\\\\"}], "d": 18446744073709551616}';
var_dump(decode($json) === json_decode($json, true, 512, JSON_BIGINT_AS_STRING));

echo "Position of errors\n";

try {
    decode('[99999999999999999999, 99999999999999999999 1]');
} catch (Json5Exception $e) {
    echo $e->getMessage(), "\n";
}

?>
--EXPECT--
Decimal
array(3) {
  [0]=>
  int(9223372036854775807)
  [1]=>
  string(19) "9223372036854775808"
  [2]=>
  string(19) "9223372036854775808"
}
array(2) {
  [0]=>
  int(-9223372036854775808)
  [1]=>
  string(20) "-9223372036854775809"
}
Hexadecimal
array(3) {
  [0]=>
  int(9223372036854775807)
  [1]=>
  string(19) "9223372036854775808"
  [2]=>
  string(39) "340282366920938463463374607431768211455"
}
array(2) {
  [0]=>
  int(-9223372036854775808)
  [1]=>
  string(20) "-9223372036854775809"
}
Floats
array(6) {
  [0]=>
  float(1.0E+20)
  [1]=>
  float(1.0E+20)
  [2]=>
  float(1.0E+20)
  [3]=>
  float(INF)
  [4]=>
  float(-INF)
  [5]=>
  float(INF)
}
Not a number
array(4) {
  ["a99999999999999999999"]=>
  string(20) "99999999999999999999"
  ["99999999999999999999"]=>
  string(21) ""99999999999999999999"
  ["b"]=>
  string(45) "'99999999999999999999 // 99999999999999999999"
  ["$"]=>
  string(20) "99999999999999999999"
}
Same as json_decode()
bool(true)
Position of errors
Syntax error: expected comma at line 1 column 45
