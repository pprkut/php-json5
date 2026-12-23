--TEST--
Test json5_decode() with the official JSON5 test suite (https://github.com/json5/json5-tests)
--FILE--
<?php
// The file extension says whether a document is valid JSON5:
//   .json, .json5: valid
//   .js, .txt:     invalid
$valid = ['json' => true, 'json5' => true, 'js' => false, 'txt' => false];
$count = array_fill_keys(array_keys($valid), 0);

$files = glob(__DIR__ . '/json5-tests/*/*');

foreach ($files as $file) {
    $extension = pathinfo($file, PATHINFO_EXTENSION);

    if (!isset($valid[$extension])) {
        continue;
    }

    $count[$extension]++;

    try {
        json5_decode(file_get_contents($file));
        $accepted = true;
    } catch (Json5Exception $e) {
        $accepted = false;
    }

    if ($accepted !== $valid[$extension]) {
        echo basename(dirname($file)), '/', basename($file), $accepted ? ' is accepted' : ' is rejected', "\n";
    }
}

var_dump($count);

?>
--EXPECT--
array(4) {
  ["json"]=>
  int(26)
  ["json5"]=>
  int(57)
  ["js"]=>
  int(6)
  ["txt"]=>
  int(25)
}
