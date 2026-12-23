--TEST--
Test json5_decode() with JSON5's number formats
--INI--
serialize_precision=-1
--FILE--
<?php
$numbers = [
    // Hexadecimal
    '0x1F', '0XdecAF', '-0x10', '+0x10', '0x0',
    // Leading and trailing decimal points
    '.5', '-.5', '+.5', '5.', '-5.', '+5.', '.5e1', '5.e-1', '0.', '.0', '-.0',
    // Explicit plus signs
    '+1', '+1.5', '+1e3', '+0',
];

foreach ($numbers as $number) {
    echo str_pad($number, 8);
    var_dump(json5_decode($number));
}

?>
--EXPECT--
0x1F    int(31)
0XdecAF int(912559)
-0x10   int(-16)
+0x10   int(16)
0x0     int(0)
.5      float(0.5)
-.5     float(-0.5)
+.5     float(0.5)
5.      float(5)
-5.     float(-5)
+5.     float(5)
.5e1    float(5)
5.e-1   float(0.5)
0.      float(0)
.0      float(0)
-.0     float(-0)
+1      int(1)
+1.5    float(1.5)
+1e3    float(1000)
+0      int(0)
