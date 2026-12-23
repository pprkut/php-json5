--TEST--
Test json5_decode() with the $flags parameter
--FILE--
<?php
echo "JSON_OBJECT_AS_ARRAY\n";
var_dump(json5_decode('{a: 1}', flags: JSON_OBJECT_AS_ARRAY));
// $associative takes precedence
var_dump(json5_decode('{a: 1}', false, flags: JSON_OBJECT_AS_ARRAY));
var_dump(json5_decode('{a: 1}', true, flags: 0));

echo "Other flags\n";
var_dump(json5_decode('{a: 1}', flags: JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT));

?>
--EXPECTF--
JSON_OBJECT_AS_ARRAY
array(1) {
  ["a"]=>
  int(1)
}
object(stdClass)#%d (1) {
  ["a"]=>
  int(1)
}
array(1) {
  ["a"]=>
  int(1)
}
Other flags
object(stdClass)#%d (1) {
  ["a"]=>
  int(1)
}
