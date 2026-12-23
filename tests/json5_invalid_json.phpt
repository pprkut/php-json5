--TEST--
Test json5_decode() with invalid JSON
--FILE--
<?php

try {
  var_dump(json5_decode(""));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode("", 1));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode("", 0));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode(".", 1));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode(".", 0));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode("<?>"));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode(";"));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode("руссиш"));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode("blah"));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode('{ "": { "": "" }'));
} catch (Json5Exception $e) {
  var_dump($e);
}

try {
  var_dump(json5_decode('{ "": "": "" } }'));
} catch (Json5Exception $e) {
  var_dump($e);
}

?>
--EXPECTF--
object(Json5Exception)#1 (7) {
  ["message":protected]=>
  string(50) "Syntax error: EOF parsing value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(0) ""
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#2 (7) {
  ["message":protected]=>
  string(50) "Syntax error: EOF parsing value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(2) {
        [0]=>
        string(0) ""
        [1]=>
        int(1)
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#1 (7) {
  ["message":protected]=>
  string(50) "Syntax error: EOF parsing value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(2) {
        [0]=>
        string(0) ""
        [1]=>
        int(0)
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#2 (7) {
  ["message":protected]=>
  string(47) "Syntax error: invalid number at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(2) {
        [0]=>
        string(1) "."
        [1]=>
        int(1)
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#1 (7) {
  ["message":protected]=>
  string(47) "Syntax error: invalid number at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(2) {
        [0]=>
        string(1) "."
        [1]=>
        int(0)
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#2 (7) {
  ["message":protected]=>
  string(47) "Syntax error: expected value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(3) "<?>"
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#1 (7) {
  ["message":protected]=>
  string(47) "Syntax error: expected value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(1) ";"
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#2 (7) {
  ["message":protected]=>
  string(47) "Syntax error: expected value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(12) "руссиш"
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#1 (7) {
  ["message":protected]=>
  string(47) "Syntax error: expected value at line 1 column 1"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(4) "blah"
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#2 (7) {
  ["message":protected]=>
  string(52) "Syntax error: EOF parsing object at line 1 column 17"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(16) "{ "": { "": "" }"
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
object(Json5Exception)#1 (7) {
  ["message":protected]=>
  string(47) "Syntax error: expected comma at line 1 column 9"
  ["string":"Exception":private]=>
  string(0) ""
  ["code":protected]=>
  int(4)
  ["file":protected]=>
  string(%d) "%s"
  ["line":protected]=>
  int(%d)
  ["trace":"Exception":private]=>
  array(1) {
    [0]=>
    array(4) {
      ["file"]=>
      string(%d) "%s"
      ["line"]=>
      int(%d)
      ["function"]=>
      string(12) "json5_decode"
      ["args"]=>
      array(1) {
        [0]=>
        string(16) "{ "": "": "" } }"
      }
    }
  }
  ["previous":"Exception":private]=>
  NULL
}
