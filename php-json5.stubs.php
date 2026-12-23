<?php

// SPDX-FileCopyrightText: Copyright 2023 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

// Stubs for php-json5

namespace {
    /**
     * Thrown if a document can't be decoded
     *
     * The code is JSON_ERROR_DEPTH, JSON_ERROR_SYNTAX, JSON_ERROR_UTF8 or JSON_ERROR_INVALID_PROPERTY_NAME.
     */
    class Json5Exception extends \JsonException
    {
        /**
         * Returns the line of the document the error is in, starting at 1
         *
         * Not to be confused with getLine(), which returns the line of the PHP file.
         */
        public function getLineNumber(): ?int {}

        /**
         * Returns the column the error is in, starting at 1
         *
         * Counted in Unicode characters, not in bytes.
         */
        public function getColumn(): ?int {}
    }

    /**
     * Decodes a JSON5 string
     *
     * @param string    $json5       The JSON5 string being decoded.
     * @param bool|null $associative When <b>TRUE</b>, returned objects will be converted into associative arrays. When
     *                               <b>NULL</b>, that depends on whether JSON_OBJECT_AS_ARRAY is set in the flags.
     * @param int       $depth       Maximum nesting depth of the structure being decoded. The value must be greater than 0,
     *                               and less than or equal to 2147483647. Values above 2048 have no further effect.
     * @param int       $flags       Bitmask of JSON_OBJECT_AS_ARRAY, JSON_BIGINT_AS_STRING, JSON_INVALID_UTF8_IGNORE and
     *                               JSON_INVALID_UTF8_SUBSTITUTE. Other flags have no effect.
     *
     * @return mixed The value encoded in JSON5 in appropriate PHP type. Values true, false and null are returned as
     *               <b>TRUE</b>, <b>FALSE</b> and <b>NULL</b> respectively.
     *
     * @throws Json5Exception If the JSON5 cannot be decoded.
     */
    function json5_decode(string $json5, ?bool $associative = null, int $depth = 512, int $flags = 0): mixed {}
}
