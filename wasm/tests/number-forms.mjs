// Number forms cover the shared index and reject lossy integer conversion.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load } from '../js/algebras.js';
const m = await load(readFileSync(process.argv[2]));
assert.equal(m.f64.cdNormF32([-1], [2, 0.5]), 4.25);
assert.equal(m.f64.cdNormRatio([-1], [2n, { num: 1n, den: 2n }]), 4.25);
assert.throws(() => m.f64.cdNormRatio([-1], [9007199254740993n, 0n]));
assert.throws(() => m.f64.cdNormRatio([-1], [{ num: 1n, den: 0n }, 0n]));
assert.throws(() => m.f64.cdNormF32([-1], [1e40, 0]));
console.log('number forms: conversion edge cases pass');
