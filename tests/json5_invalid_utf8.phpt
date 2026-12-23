--TEST--
Test json5_decode() with invalid UTF-8
--FILE--
<?php
function decode(string $json5, int $flags = 0): string {
    try {
        return json_encode(json5_decode($json5, true, 512, $flags), JSON_UNESCAPED_UNICODE);
    } catch (Json5Exception $e) {
        return $e->getCode() . ': ' . $e->getMessage();
    }
}

$documents = [
    'Single byte' => "'a\xFFb'",
    'Incomplete character' => "'a\xE2\x82b'",
    'Surrogate' => "'a\xED\xA0\x80b'",
    'Key' => "{'a\xFF': 1}",
    'Comment' => "/* \xFF */ 1",
    'After valid characters' => "[\n'äö\xFF']",
    'Valid replacement character' => "'\u{FFFD}\xFF'",
    'Escaped' => "['a\\\xFFn', 'b\\\\\xFFn', 'c\\\xFF']",
    'End of comment' => "/* *\xFF/ 1 // */ 2",
    'Between numbers' => "[1\xFF2]",
    'Unquoted key' => "{a\xFF: 1}",
];

foreach ($documents as $description => $json5) {
    echo "$description\n";
    echo '  ', decode($json5), "\n";
    echo '  ', decode($json5, JSON_INVALID_UTF8_IGNORE), "\n";
    echo '  ', decode($json5, JSON_INVALID_UTF8_SUBSTITUTE), "\n";
}

echo "Both flags\n";
echo '  ', decode("'a\xFFb'", JSON_INVALID_UTF8_IGNORE | JSON_INVALID_UTF8_SUBSTITUTE), "\n";

echo "Error code\n";
var_dump(str_starts_with(decode("\xFF"), JSON_ERROR_UTF8 . ':'));

?>
--EXPECT--
Single byte
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 3
  "ab"
  "a�b"
Incomplete character
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 3
  "ab"
  "a��b"
Surrogate
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 3
  "ab"
  "a���b"
Key
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 4
  {"a":1}
  {"a�":1}
Comment
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 4
  1
  1
After valid characters
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 2 column 4
  ["äö"]
  ["äö�"]
Valid replacement character
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 3
  "�"
  "��"
Escaped
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 5
  ["an","b\\n","c"]
  ["a�n","b\\�n","c�"]
End of comment
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 5
  2
  2
Between numbers
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 3
  4: Syntax error: expected comma at line 1 column 3
  4: Syntax error: expected comma at line 1 column 3
Unquoted key
  5: Malformed UTF-8 characters, possibly incorrectly encoded at line 1 column 3
  4: Syntax error: expected colon at line 1 column 3
  4: Syntax error: expected colon at line 1 column 3
Both flags
  "a�b"
Error code
bool(true)
