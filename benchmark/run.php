<?php

// SPDX-FileCopyrightText: Copyright 2026 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

// Compares json5_decode() with json_decode() and userspace JSON5 decoders, see README.md

declare(strict_types=1);

use ColinODell\Json5\Json5Decoder;
use Serafim\Json5\Json5;

// Each decoder is measured several times with each document. They take turns, so if something else slows
// down the computer for a while, it doesn't affect just one of them.
const ROUNDS = 6;

// How long to measure per round, in seconds. Always enough for one call.
const DURATION = 0.2;

function fail(string $message): never
{
    fwrite(STDERR, "$message\n");
    exit(1);
}

// The userspace decoders define json5_decode() if it doesn't exist, so check this first
if (!extension_loaded('php-json5')) {
    fail('php-json5 is not loaded');
}

if (extension_loaded('xdebug')) {
    fail('Xdebug makes the results useless, please disable it');
}

if (!is_file(__DIR__ . '/vendor/autoload.php')) {
    fail('Please run "composer install" in ' . __DIR__);
}

require __DIR__ . '/vendor/autoload.php';

/**
 * Returns a list of records, like the response of an API
 */
function records(int $count): array
{
    $records = [];

    for ($i = 0; $i < $count; $i++) {
        $records[] = [
            'id' => $i,
            'name' => "Üser $i",
            'active' => $i % 3 === 0,
            'score' => $i / 7,
            'tags' => ['first', 'second', 'third'],
            'address' => ['street' => "Main \"Street\" $i", 'city' => 'Amsterdam', 'zip' => null],
            'comment' => str_repeat('Lorem ipsum dolor sit amet. ', $i % 5),
        ];
    }

    return $records;
}

/**
 * Encodes a value with as much JSON5 syntax as possible
 */
function encodeJson5(mixed $value, string $indent = ''): string
{
    if (!is_array($value)) {
        return match (true) {
            is_string($value) => "'" . strtr($value, ['\\' => '\\\\', "'" => "\\'"]) . "'",
            is_int($value) => $value % 2 === 0 ? '0x' . dechex($value) : "+$value",
            default => json_encode($value),
        };
    }

    $isList = array_is_list($value);
    $result = $isList ? '[' : '{';

    foreach ($value as $key => $item) {
        $result .= $isList ? "\n$indent  " : "\n$indent  // The $key\n$indent  $key: ";
        $result .= encodeJson5($item, "$indent  ") . ',';
    }

    return "$result\n$indent" . ($isList ? ']' : '}');
}

/**
 * Returns the time a call takes, in seconds
 *
 * That's the fastest one. The others do the same work, but are slowed down by something else.
 */
function measure(callable $decode, string $document): float
{
    $end = hrtime(true) + DURATION * 1e9;

    // Several calls at once for small documents, as the clock isn't precise enough for a single one
    $calls = 1;

    while (($time = measureCalls($decode, $document, $calls)) < 0.001) {
        $calls *= 2;
    }

    while (hrtime(true) < $end) {
        $time = min($time, measureCalls($decode, $document, $calls));
    }

    return $time / $calls;
}

function measureCalls(callable $decode, string $document, int $calls): float
{
    $start = hrtime(true);

    for ($i = 0; $i < $calls; $i++) {
        $decode($document);
    }

    return (hrtime(true) - $start) / 1e9;
}

function formatTime(float $seconds): string
{
    return $seconds < 0.001
        ? sprintf('%.1f µs', $seconds * 1e6)
        : sprintf('%s ms', number_format($seconds * 1e3, 1));
}

ini_set('memory_limit', '-1');

$decoders = [
    'json_decode()' => fn (string $document) => json_decode($document, flags: JSON_THROW_ON_ERROR),
    'json5_decode()' => fn (string $document) => json5_decode($document),
    'colinodell/json5' => fn (string $document) => Json5Decoder::decode($document),
    'serafim/json5' => fn (string $document) => Json5::decode($document),
];

$options = JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE;
$documents = [
    'Small JSON' => json_encode(records(2), $options),
    'Large JSON' => json_encode(records(4000), $options),
    'Small JSON5' => encodeJson5(records(2)),
    'Large JSON5' => encodeJson5(records(4000)),
];

echo '| Document | ', implode(' | ', array_keys($decoders)), " |\n";
echo '| --- |', str_repeat(' ---: |', count($decoders)), "\n";

foreach ($documents as $name => $document) {
    $expected = json5_decode($document);
    $times = [];

    for ($round = 0; $round < ROUNDS; $round++) {
        foreach ($decoders as $decoder => $decode) {
            // Only supports plain JSON
            if ($decoder === 'json_decode()' && !str_ends_with($name, ' JSON')) {
                continue;
            }

            if ($round === 0 && $decode($document) != $expected) {
                fail("$decoder returns a different result");
            }

            $times[$decoder] = min($times[$decoder] ?? INF, measure($decode, $document));
        }
    }

    printf('| %s (%s kB) |', $name, number_format(strlen($document) / 1000, 1));

    foreach (array_keys($decoders) as $decoder) {
        printf(' %s |', isset($times[$decoder]) ? formatTime($times[$decoder]) : '–');
    }

    echo "\n";
}
