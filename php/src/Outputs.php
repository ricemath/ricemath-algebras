<?php

declare(strict_types=1);

namespace RiceMath\Algebras;

/** The named results of a function that gives more than one result. */
final readonly class Outputs
{
    /** @param array<string, mixed> $values The results by the name of the C argument. */
    public function __construct(public array $values)
    {
    }

    /** Return one result by name. */
    public function get(string $name): mixed
    {
        if (!array_key_exists($name, $this->values)) {
            throw new AlgebrasException(ErrorKind::InvalidInput, "no result named $name", null, $name);
        }
        return $this->values[$name];
    }
}
