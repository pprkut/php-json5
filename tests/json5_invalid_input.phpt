--TEST--
Test calling json5_decode() with NULL
--FILE--
<?php

try {
  var_dump(json5_decode(NULL));
} catch (Json5Exception $e) {
  var_dump($e->getMessage());
}

?>
--EXPECTF--
Deprecated: json5_decode(): Passing null to parameter #1 ($json5) of type string is deprecated in %s on line %d
string(50) "Syntax error: EOF parsing value at line 1 column 1"
