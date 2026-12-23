--TEST--
Test that json5_decode() converts its arguments like json_decode()
--FILE--
<?php
class StringableObject {
    public function __toString(): string {
        return '[1]';
    }
}

class ThrowingObject {
    public function __toString(): string {
        throw new LogicException('Thrown by __toString()');
    }
}

$deprecations = [];

set_error_handler(function (int $level, string $message) use (&$deprecations): bool {
    $deprecations[] = $message;

    return true;
}, E_DEPRECATED);

function call(string $function, array $arguments): string {
    global $deprecations;

    $deprecations = [];

    try {
        $result = var_export($function(...$arguments), true);
    } catch (Throwable $e) {
        $result = $e::class . ': ' . $e->getMessage();
    }

    // The names of the function and its first parameter are the only difference
    return str_replace('json5', 'json', implode("\n", [...$deprecations, $result]));
}

$calls = [
    // $json5
    [123], [1.5], [true], [new StringableObject], [new ThrowingObject], [[]], [new stdClass],
    // $associative
    ['{}', 1], ['{}', '0'], ['{}', 'a'], ['{}', 1.5], ['{}', null], ['{}', []], ['{}', new stdClass],
    // $depth
    ['[]', null, '5'], ['[]', null, 5.0], ['[]', null, 5.5], ['[]', null, '5.5'], ['[]', null, 1e30],
    ['[]', null, '5a'], ['[]', null, 'a'], ['[]', null, null], ['[]', null, []],
    // $flags
    ['{}', null, 512, '1'], ['{}', null, 512, 1.0], ['{}', null, 512, null], ['{}', null, 512, 'a'],
    // Number of arguments
    [], ['1', null, 512, 0, 0],
];

foreach ($calls as $arguments) {
    $expected = call('json_decode', $arguments);
    $actual = call('json5_decode', $arguments);

    if ($expected !== $actual) {
        echo json_encode($arguments), ":\n- $expected\n+ $actual\n";
    }
}

echo "Null\n";
echo call('json5_decode', [null]), "\n";

?>
--EXPECT--
Null
json_decode(): Passing null to parameter #1 ($json) of type string is deprecated
Json5Exception: Syntax error: EOF parsing value at line 1 column 1
