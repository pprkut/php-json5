--TEST--
Test the Json5Exception thrown by json5_decode()
--FILE--
<?php
function test(string $json5, int $depth = 512): void {
    try {
        json5_decode($json5, false, $depth);
        echo "No exception\n";
    } catch (Json5Exception $e) {
        $position = " at line {$e->getLineNumber()} column {$e->getColumn()}";
        var_dump($e->getMessage(), str_ends_with($e->getMessage(), $position));
    }
}

echo "Position\n";
test('[1 2]');
test("{\n  a: 1,\n  b 2\n}");
test("[1,\r\n2,\r3,\u{2028}4 5]");
// Counted in characters, not in bytes
test('["äöü", €]');

echo "Document that ends too early\n";
test('');
test("[1,\n[2");
test("{\n  a:");
test('"abc');

echo "Document followed by something else\n";
test('1 2');
test('[] ]');
test('{} {');

echo "Numbers\n";
test('[1.2.3]');
test('010');

echo "Depth\n";
test("[\n  [1]]", 2);

echo "Property names\n";
test('{a: 1, "\0b": 2}');
test('{"\0": 1');
var_dump(json5_decode('{"\0b": 2}', true) === ["\0b" => 2]);

echo "Invalid UTF-8\n";
test("[\n'\u{E4}\xFF']");

echo "Class\n";

function throw_exception(): void {
    json5_decode('[');
}

try {
    throw_exception();
} catch (JsonException $e) {
    var_dump($e::class, $e->getCode() === JSON_ERROR_SYNTAX);
    // The position in the PHP file, not in the document
    $line = (new ReflectionFunction('throw_exception'))->getStartLine() + 1;
    var_dump($e->getFile() === __FILE__, $e->getLine() === $line);
    var_dump(array_column($e->getTrace(), 'function'));
}

try {
    json5_decode('[]', false, 1);
} catch (JsonException $e) {
    var_dump($e->getCode() === JSON_ERROR_DEPTH);
}

try {
    json5_decode('{"\0": 1}');
} catch (JsonException $e) {
    var_dump($e->getCode() === JSON_ERROR_INVALID_PROPERTY_NAME);
}

try {
    json5_decode("\xFF");
} catch (JsonException $e) {
    var_dump($e->getCode() === JSON_ERROR_UTF8);
}

echo "Created in PHP\n";
$e = new Json5Exception('Message', 123, new Exception('Previous'));
var_dump($e->getMessage(), $e->getCode(), $e->getPrevious()->getMessage());
var_dump($e->getLineNumber(), $e->getColumn());

?>
--EXPECT--
Position
string(47) "Syntax error: expected comma at line 1 column 4"
bool(true)
string(47) "Syntax error: expected colon at line 3 column 5"
bool(true)
string(47) "Syntax error: expected comma at line 4 column 3"
bool(true)
string(47) "Syntax error: expected value at line 1 column 9"
bool(true)
Document that ends too early
string(50) "Syntax error: EOF parsing value at line 1 column 1"
bool(true)
string(50) "Syntax error: EOF parsing array at line 2 column 3"
bool(true)
string(50) "Syntax error: EOF parsing value at line 2 column 5"
bool(true)
string(51) "Syntax error: EOF parsing string at line 1 column 5"
bool(true)
Document followed by something else
string(52) "Syntax error: trailing characters at line 1 column 3"
bool(true)
string(52) "Syntax error: trailing characters at line 1 column 4"
bool(true)
string(52) "Syntax error: trailing characters at line 1 column 4"
bool(true)
Numbers
string(47) "Syntax error: invalid number at line 1 column 2"
bool(true)
string(45) "Syntax error: leading zero at line 1 column 1"
bool(true)
Depth
string(47) "Maximum stack depth exceeded at line 2 column 3"
bool(true)
Property names
string(55) "The decoded property name is invalid at line 1 column 8"
bool(true)
string(55) "The decoded property name is invalid at line 1 column 2"
bool(true)
bool(true)
Invalid UTF-8
string(75) "Malformed UTF-8 characters, possibly incorrectly encoded at line 2 column 3"
bool(true)
Class
string(14) "Json5Exception"
bool(true)
bool(true)
bool(true)
array(2) {
  [0]=>
  string(12) "json5_decode"
  [1]=>
  string(15) "throw_exception"
}
bool(true)
bool(true)
bool(true)
Created in PHP
string(7) "Message"
int(123)
string(8) "Previous"
NULL
NULL
