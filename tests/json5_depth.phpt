--TEST--
Test json5_decode() with the $depth parameter and deeply nested input
--FILE--
<?php
function arrays(int $levels): string {
    return str_repeat('[', $levels) . str_repeat(']', $levels);
}

function objects(int $levels): string {
    return str_repeat('{"a":', $levels) . '1' . str_repeat('}', $levels);
}

function decode(string $json5, mixed ...$args): string {
    try {
        return gettype(json5_decode($json5, ...$args));
    } catch (Throwable $e) {
        return $e::class . ': ' . $e->getMessage();
    }
}

echo "Same limits as json_decode()\n";
$documents = ['1', '[]', '{}', '[1]', '[[]]', '{"a":{}}', '[{"a":[]}]', '[[],[],[]]', '[[],[[]],[]]'];

foreach ($documents as $document) {
    foreach ([1, 2, 3, 4] as $depth) {
        foreach ([false, true] as $associative) {
            json_decode($document, $associative, $depth);
            $expected = json_last_error() === JSON_ERROR_NONE;
            $actual = decode($document, $associative, $depth);

            if ($expected === str_contains($actual, 'Maximum stack depth exceeded')) {
                echo "$document with a depth of $depth: $actual\n";
            }
        }
    }
}

echo "Default\n";
var_dump(decode(arrays(511)));
var_dump(decode(arrays(512)));
var_dump(decode(objects(511)));
var_dump(decode(objects(512)));
var_dump(decode(objects(511), true));
var_dump(decode(objects(512), true));

echo "Highest possible depth\n";
var_dump(decode(arrays(2047), depth: 2147483647));
var_dump(decode(arrays(2048), depth: 2147483647));
var_dump(decode(objects(2047), depth: 2147483647));
var_dump(decode(objects(2048), depth: 2147483647));

echo "Input that used to crash\n";
var_dump(decode(arrays(50000)));
var_dump(decode(arrays(50000), depth: 2147483647));
var_dump(decode(str_repeat('[', 1000000)));

echo "Invalid depths\n";
var_dump(decode('1', false, 0));
var_dump(decode('1', false, -1));
var_dump(decode('1', false, 2147483648));

?>
--EXPECT--
Same limits as json_decode()
Default
string(5) "array"
string(65) "Json5Exception: Maximum stack depth exceeded at line 1 column 512"
string(6) "object"
string(66) "Json5Exception: Maximum stack depth exceeded at line 1 column 2556"
string(5) "array"
string(66) "Json5Exception: Maximum stack depth exceeded at line 1 column 2556"
Highest possible depth
string(5) "array"
string(66) "Json5Exception: Maximum stack depth exceeded at line 1 column 2048"
string(6) "object"
string(67) "Json5Exception: Maximum stack depth exceeded at line 1 column 10236"
Input that used to crash
string(65) "Json5Exception: Maximum stack depth exceeded at line 1 column 512"
string(66) "Json5Exception: Maximum stack depth exceeded at line 1 column 2048"
string(65) "Json5Exception: Maximum stack depth exceeded at line 1 column 512"
Invalid depths
string(71) "ValueError: json5_decode(): Argument #3 ($depth) must be greater than 0"
string(71) "ValueError: json5_decode(): Argument #3 ($depth) must be greater than 0"
string(89) "ValueError: json5_decode(): Argument #3 ($depth) must be less than or equal to 2147483647"
