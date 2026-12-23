--TEST--
Test json5_decode() with the largest and the smallest hexadecimal integer
--SKIPIF--
<?php
if (PHP_INT_SIZE != 8) die("skip this test is for 64bit platform only");
?>
--FILE--
<?php
var_dump(json5_decode('0x7FFFFFFFFFFFFFFF') === PHP_INT_MAX);
var_dump(json5_decode('-0x8000000000000000') === PHP_INT_MIN);

?>
--EXPECT--
bool(true)
bool(true)
