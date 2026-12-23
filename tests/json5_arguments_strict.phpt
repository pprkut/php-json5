--TEST--
Test that json5_decode() doesn't convert its arguments with strict_types
--FILE--
<?php
declare(strict_types=1);

class StringableObject {
    public function __toString(): string {
        return '[1]';
    }
}

$calls = [[123], [null], [new StringableObject], ['1', 1], ['1', null, '5'], ['1', null, 5.0], ['1', null, 512, '0']];

foreach ($calls as $arguments) {
    try {
        var_dump(json5_decode(...$arguments));
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
}

var_dump(json5_decode('1', null, 512, 0));

?>
--EXPECT--
json5_decode(): Argument #1 ($json5) must be of type string, int given
json5_decode(): Argument #1 ($json5) must be of type string, null given
json5_decode(): Argument #1 ($json5) must be of type string, StringableObject given
json5_decode(): Argument #2 ($associative) must be of type ?bool, int given
json5_decode(): Argument #3 ($depth) must be of type int, string given
json5_decode(): Argument #3 ($depth) must be of type int, float given
json5_decode(): Argument #4 ($flags) must be of type int, string given
int(1)
