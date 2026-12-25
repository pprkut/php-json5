--TEST--
Test that the objects json5_decode() returns can be used like any other object
--FILE--
<?php
$object = json5_decode('{a: 1, "2": "two", "": [], b: {c: null}, a: "last", "with space": {}}');

echo "Reading\n";
var_dump($object->a, $object->{'2'}, $object->{2}, $object->{''}, isset($object->b), isset($object->b->c));

echo "Same as json_decode()\n";
$json = '{"a": 1, "2": "two", "": [], "b": {"c": null}, "a": "last", "with space": {}}';
var_dump($object == json_decode($json), serialize($object) === serialize(json_decode($json)));

echo "Writing\n";
$clone = clone $object;
$array = (array) $object;
$object->a = 'changed';
$object->new = true;
unset($object->b, $object->{'2'}, $object->{'with space'});
var_dump($object);
var_dump($clone->a, count(get_object_vars($clone)), $array['a'], $array[2]);

echo "Iterating\n";

foreach ($clone as $name => &$value) {
    echo $name, "\n";
    $value = null;
}

unset($value);
var_dump(json_encode($clone));

echo "Empty\n";
$empty = json5_decode('{}');
var_dump($empty, (array) $empty, $empty == new stdClass);
$empty->a = 1;
var_dump($empty);

echo "Circular\n";
$circular = json5_decode('{a: {b: {}}}');
$circular->a->b->c = $circular;
unset($circular);
var_dump(gc_collect_cycles() > 0);

?>
--EXPECT--
Reading
string(4) "last"
string(3) "two"
string(3) "two"
array(0) {
}
bool(true)
bool(false)
Same as json_decode()
bool(true)
bool(true)
Writing
object(stdClass)#1 (3) {
  ["a"]=>
  string(7) "changed"
  [""]=>
  array(0) {
  }
  ["new"]=>
  bool(true)
}
string(4) "last"
int(5)
string(4) "last"
string(3) "two"
Iterating
a
2

b
with space
string(54) "{"a":null,"2":null,"":null,"b":null,"with space":null}"
Empty
object(stdClass)#5 (0) {
}
array(0) {
}
bool(true)
object(stdClass)#5 (1) {
  ["a"]=>
  int(1)
}
Circular
bool(true)
