<?php

// SPDX-FileCopyrightText: Copyright 2023 Heinz Wiesinger, Amsterdam, The Netherlands
// SPDX-License-Identifier: MIT

// Stubs for php-json5

namespace {
    /**
     * Decodes a JSON5 string
     *
     * @param string    $json5       The JSON5 string being decoded.
     * @param bool|null $associative When <b>TRUE</b>, returned objects will be converted into associative arrays.
     * @param int       $depth       Maximum nesting depth of the structure being decoded. The value must be greater than 0,
     *                               and less than or equal to 2147483647. Values above 2048 have no further effect.
     *
     * @return mixed The value encoded in JSON5 in appropriate PHP type. Values true, false and null (case-insensitive)
     *               are returned as <b>TRUE</b>, <b>FALSE</b> and <b>NULL</b> respectively. <b>NULL<b> is returned if
     *               the JSON5 cannot be decoded.
     */
    function json5_decode(string $json5, ?bool $associative = null, int $depth = 512): mixed {}
}
