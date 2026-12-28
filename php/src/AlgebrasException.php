<?php

declare(strict_types=1);

namespace RiceMath\Algebras;

/** An error of the C library, or an input that the package rejects before the call. */
final class AlgebrasException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly ?int $argumentPosition = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message);
    }
}
