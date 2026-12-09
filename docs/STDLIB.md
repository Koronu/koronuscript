# Koronuscript — Standard Library Reference

The standard library has two layers:

- **Native modules** (`src/stdlib/*.rs`) — functions implemented directly in
  Rust inside the interpreter.
- **Library modules** (`lib/*.kst`) — Koronuscript files that declare native
  bindings (and, for `math`, write plain Koronuscript functions on top).

All functions are namespaced: after `import string` you call
`string.upper(...)`. The full resolution rules are described in
[LANGUAGE.md, section 11](LANGUAGE.md#11-modules-and-import).

## Contents

- [Built-ins](#built-ins)
- [math](#math)
- [array](#array)
- [dict](#dict)
- [string](#string)
- [json](#json)
- [random](#random)
- [os](#os)
- [datetime](#datetime)
- [http](#http)

## Built-ins

Available everywhere without any import:

| Function | Description |
| --- | --- |
| `int(x)` | Convert to Integer. Floats are truncated (`int(3.9)` → `3`); numeric strings are parsed |
| `float(x)` | Convert to Float. Integers are converted; numeric strings are parsed |
| `str(x)` | Convert any value to its display string |
| `len(x)` | Length of a string (characters), array (elements) or dict (entries) |

## math

`import math` — nine native functions plus six plain Koronuscript functions
and the constant `pi` (defined in `lib/math.kst`).

| Function | Description |
| --- | --- |
| `math.sqrt(x)` | Square root; negative input is a runtime error. Returns Float |
| `math.floor(x)` | Largest integer ≤ x, as Float |
| `math.ceil(x)` | Smallest integer ≥ x, as Float |
| `math.round(x)` | Rounded to nearest, as Float |
| `math.sin(x)` / `math.cos(x)` / `math.tan(x)` | Trigonometric functions (radians), Float |
| `math.pow(base, exp)` | `base` raised to `exp`, Float |
| `math.abs(x)` | Absolute value; preserves Integer/Float |
| `math.add(a, b)` / `math.sub(a, b)` / `math.mul(a, b)` / `math.div(a, b)` | Basic arithmetic, written in Koronuscript (`lib/math.kst`) |
| `math.min(a, b)` / `math.max(a, b)` | Smaller/larger of two numbers, written in Koronuscript |
| `math.pi` | The constant π as a Float — usable in expressions: `math.pi > 3` |

## array

`import array` — arrays are values; all functions return **new** arrays, so
keep the result: `nums = array.push(nums, 4)`.

| Function | Description |
| --- | --- |
| `array.push(arr, v)` | Append `v`, new array |
| `array.pop(arr)` | Remove and discard the last element, new array (empty input → empty array) |
| `array.first(arr)` | First element, or `null` if empty |
| `array.last(arr)` | Last element, or `null` if empty |
| `array.slice(arr, start, end)` | Elements from `start` up to **excluding** `end`; out-of-range or reversed bounds are a runtime error |
| `array.contains(arr, v)` | `true` if any element equals `v` |
| `array.index_of(arr, v)` | Index of the first equal element, or `-1` |
| `array.reverse(arr)` | Reversed copy |
| `array.join(arr, sep)` | Concatenate the display form of every element, separated by `sep`; returns String |
| `array.sort(arr)` | Sorted copy. Strings sort lexicographically; arrays of only integers sort with full 64-bit precision; anything numeric otherwise sorts numerically; mixed non-numeric types are a runtime error |
| `array.clear()` | New, empty array |

## dict

`import dict` — dicts map string keys to values; functions return new dicts,
so keep the result.

| Function | Description |
| --- | --- |
| `dict.keys(d)` | Sorted array of keys (Strings) |
| `dict.values(d)` | Values ordered by their keys' sort order |
| `dict.has(d, k)` | `true` if key `k` exists |
| `dict.get(d, k, default)` | Value at `k`, or `default` if missing |
| `dict.set(d, k, v)` | Copy of `d` with `k` set to `v` |
| `dict.remove(d, k)` | Copy of `d` without key `k` |
| `dict.len(d)` | Number of entries |
| `dict.clear()` | New, empty dict |

## string

`import string` — strings are immutable; every function returns a new value.

| Function | Description |
| --- | --- |
| `string.upper(s)` / `string.lower(s)` | Uppercase / lowercase copy (Unicode-aware) |
| `string.len(s)` | Number of characters (same as the built-in `len`) |
| `string.trim(s)` | Copy without leading/trailing whitespace |
| `string.split(s, sep)` | Array of parts; an empty separator splits into characters |
| `string.join(arr, sep)` | Join an array's display values with `sep` |
| `string.replace(s, old, new)` | Replace all occurrences of `old` |
| `string.contains(s, sub)` | `true` if `sub` occurs in `s` |
| `string.starts_with(s, prefix)` / `string.ends_with(s, suffix)` | Prefix/suffix test |
| `string.slice(s, start, end)` | Substring from `start` up to **excluding** `end` (character-based) |
| `string.char_at(s, i)` | Single-character string at index `i` |
| `string.reverse(s)` | Reversed copy |
| `string.repeat(s, n)` | `s` repeated `n` times |

## json

`import json` — self-contained JSON parser/serializer (no external crate).

| Function | Description |
| --- | --- |
| `json.parse(s)` | Parse JSON text into Koronuscript values: objects → Dict, arrays → Array, strings/numbers/booleans/null map directly. Malformed input is a runtime error |
| `json.stringify(v)` | Serialize any value to JSON text; dict keys are output in **non-deterministic order** (Rust HashMap) |

Notes: Unicode `\uXXXX` escapes are supported; a lone surrogate (e.g. half of
an emoji pair) is silently dropped.

## random

`import random` — powered by the `rand` crate's thread-local generator.

| Function | Description |
| --- | --- |
| `random.int(min, max)` | Integer in `[min, max]` **inclusive**; `min > max` is an error |
| `random.float()` | Float in `[0.0, 1.0)` |
| `random.bool()` | `true` or `false` |
| `random.choice(arr)` | Random element; empty array is an error |
| `random.shuffle(arr)` | Shuffled copy |

## os

`import os` — direct filesystem and process-environment access. Paths are
plain strings, relative paths resolve against the current working directory.

| Function | Description |
| --- | --- |
| `os.cwd()` | Current working directory as a String |
| `os.chdir(path)` | Change the working directory |
| `os.listdir(path)` | Sorted array of entry names in `path` (empty string means `.`) |
| `os.read(path)` | Whole file as a String (UTF-8) |
| `os.write(path, content)` | Write (truncate existing) |
| `os.append(path, content)` | Append; creates the file if missing |
| `os.exists(path)` | `true` if the path exists |
| `os.is_dir(path)` / `os.is_file(path)` | Type tests |
| `os.mkdir(path)` | Create a directory, including missing parents |
| `os.remove(path)` | **Deletes files and, for directories, the whole tree recursively** — use with care |

## datetime

`import datetime` — all values are **UTC**, based on Unix epoch seconds.

| Function | Description |
| --- | --- |
| `datetime.now()` | Current time as epoch seconds (Integer) |
| `datetime.year(ts)` | Calendar year (proleptic Gregorian, valid for negative timestamps too) |
| `datetime.month(ts)` | Month 1–12 |
| `datetime.day(ts)` | Day of month 1–31 |
| `datetime.hour(ts)` / `datetime.minute(ts)` / `datetime.second(ts)` | Time-of-day components of the epoch seconds |

## http

`import http` — blocking HTTP client built on [ureq](https://docs.rs/ureq).
All four functions return a **response dict**:

```text
{status: 200, body: "..."}
```

| Function | Description |
| --- | --- |
| `http.get(url)` | GET request |
| `http.post(url, body)` | POST `body` (string) with `Content-Type: application/json` |
| `http.put(url, body)` | PUT `body`, same content type |
| `http.delete(url)` | DELETE request |

HTTP error statuses (4xx/5xx) are **not** runtime errors — they come back as
a normal response dict with the error status code. Connection or DNS failures
raise a runtime error. There is no timeout configuration, no HTTPS
certificate customization and no streaming: the whole body is read into
memory.
