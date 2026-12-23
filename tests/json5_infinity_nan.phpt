--TEST--
Test json5_decode() with Infinity and NaN
--FILE--
<?php
var_dump(json5_decode('[Infinity, +Infinity, -Infinity, NaN, +NaN, -NaN]'));

?>
--EXPECT--
array(6) {
  [0]=>
  float(INF)
  [1]=>
  float(INF)
  [2]=>
  float(-INF)
  [3]=>
  float(NAN)
  [4]=>
  float(NAN)
  [5]=>
  float(NAN)
}
