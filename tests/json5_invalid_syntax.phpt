--TEST--
Test json5_decode() with syntax that JSON5 doesn't allow either
--FILE--
<?php
$invalid = [
    // Comments
    '/* /* nested */ */ 1',
    // Keys
    '{a-b: 1}', '{\u0020: 1}', '{\x61: 1}',
    // Commas
    '[1,,]', '{a: 1,,}',
    // Strings
    "'a\"", "'a\nb'", "'a\rb'", "'\\1'", "'\\01'", "'\\x4'", "'\\u004'", "'\\uD83D'", "'\\uDE00'",
    // Numbers and literals
    '- 1', '++1', '0x1.5', '1_000', 'infinity', 'nan', 'TRUE', 'Null', 'undefined',
    // More than one value
    '1 2', '1 null', '1 nul', '1 "', '1 [', '[] ]', '{} {', '1 /*',
];

foreach ($invalid as $json5) {
    try {
        var_dump($json5, json5_decode($json5));
    } catch (Json5Exception $e) {
        // Expected
    }
}

echo "Done\n";

?>
--EXPECT--
Done
