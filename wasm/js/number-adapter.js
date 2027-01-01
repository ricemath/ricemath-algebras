// Shared numeric conversion for the generated JavaScript forms.
/**
 * @param {unknown} value
 * @param {(field: string, reason: string) => never} fail
 * @returns {number}
 */
function ratioNumber(value, fail) {
  let num;
  let den;
  if (typeof value === 'bigint') {
    num = value;
    den = 1n;
  } else if (value !== null && typeof value === 'object' && 'num' in value && 'den' in value) {
    ({ num, den } = value);
  }
  if (typeof num !== 'bigint' || typeof den !== 'bigint') return fail('input', 'expected bigint or bigint ratio');
  const limit = 1n << 63n;
  if (num < -limit || num >= limit || den < -limit || den >= limit) return fail('input', 'ratio parts must fit signed 64-bit integers');
  if (den === 0n) return fail('input', 'zero denominator');
  if (num % den === 0n && BigInt(Number(num / den)) !== num / den) return fail('input', 'integer is not exactly representable in f64');
  return Number(num) / Number(den);
}

/**
 * @param {unknown} value
 * @param {(field: string, reason: string) => never} fail
 * @returns {number}
 */
function single(value, fail) {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fail('input', 'expected finite number');
  const result = Math.fround(value);
  if (!Number.isFinite(result)) return fail('input', 'value exceeds f32 range');
  return result;
}

/**
 * @param {unknown} value
 * @param {(field: string, reason: string) => never} fail
 * @returns {unknown}
 */
function singleResult(value, fail) {
  if (typeof value === 'number') return single(value, fail);
  if (Array.isArray(value)) return Object.freeze(value.map((v) => singleResult(v, fail)));
  if (value !== null && typeof value === 'object') {
    return Object.freeze(Object.fromEntries(Object.entries(value).map(([k, v]) => [k, singleResult(v, fail)])));
  }
  return value;
}

/**
 * Install generated forms without changing the order of the existing wire members.
 * @param {object} target
 * @param {string} group
 * @param {Record<string, [number[], string[]]>} metadata
 * @param {(field: string, reason: string) => never} fail
 */
export function installNumberForms(target, group, metadata, fail) {
  const methods = /** @type {Record<string, (...args: unknown[]) => unknown>} */ (target);
  for (const [key, [indices, forms]] of Object.entries(metadata)) {
    const [table, member] = key.split(':');
    if (table !== group) continue;
    for (const form of forms) {
      Object.defineProperty(target, member + form, {
        enumerable: true,
        /** @param {...unknown} args */
        value: (...args) => {
          const converted = args.map((v, i) => {
            if (!indices.includes(i)) return v;
            const convert = (/** @type {unknown} */ x) => form === 'F32' ? single(x, fail) : ratioNumber(x, fail);
            if (Array.isArray(v) || ArrayBuffer.isView(v)) return Array.from(/** @type {ArrayLike<unknown>} */ (v), convert);
            return convert(v);
          });
          const result = methods[member](...converted);
          return form === 'F32' ? singleResult(result, fail) : result;
        },
      });
    }
  }
}
