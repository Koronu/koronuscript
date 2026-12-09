# Koronuscript — Language Reference

Koronuscript is an experimental scripting language executed by a tree-walking
interpreter written in Rust. This document is the complete reference for the
language as implemented in version 1.0.0.

Everything described here reflects the actual, verified behaviour of the
interpreter — including the quirks, which are intentional parts of the design.

> **Reminder:** this language was created by an AI as a syntax-design
> experiment. It has no production ambitions.

## Table of contents

1. [Running programs](#1-running-programs)
2. [Lexical structure](#2-lexical-structure)
3. [Values and types](#3-values-and-types)
4. [Variables — the keyword system](#4-variables--the-keyword-system)
5. [Printing: `print(...)`](#5-printing-print)
6. [Input: `ask(...)`](#6-input-ask)
7. [Operators](#7-operators)
8. [Control flow](#8-control-flow)
9. [Functions](#9-functions)
10. [Native declarations](#10-native-declarations)
11. [Modules and `import`](#11-modules-and-import)
12. [Built-in functions](#12-built-in-functions)
13. [Errors](#13-errors)
14. [Grammar sketch](#14-grammar-sketch)
15. [Known quirks and limitations](#15-known-quirks-and-limitations)

---

## 1. Running programs

Koronuscript programs are UTF-8 text files with the `.kst` extension, executed
by the `koronu` binary:

```bash
koronu run program.kst       # run a program
koronu --version             # version information
```

A program runs top to bottom: every statement is executed as it is parsed and
the interpreter prints runtime errors to stderr and exits with a non-zero
status on the first failure. There is no REPL and no separate compile step.

## 2. Lexical structure

| Element | Rules |
| --- | --- |
| Comments | `#` to end of line, and `/* ... */` block comments (nesting is not supported; an unterminated block comment is a lex error) |
| Identifiers | Unicode letters, digits and `_`; may not start with a digit. Everything that is not a reserved word can be used as an identifier |
| Reserved words | `print`, `ask`, `if`, `else`, `while`, `do`, `for`, `to`, `step`, `break`, `continue`, `func`, `native`, `return`, `import`, `AND`, `OR`, `NOT`, `null`, `true`, `false` — note that logical operators are **uppercase**; lowercase `and` / `or` / `not` are not keywords and do not work |
| Numbers | Integers are 64-bit (`42`). Floats need a digit after the dot (`3.14`); `.5` and exponents (`1e6`) are not supported. Negative numbers are produced with unary minus |
| Strings | Double-quoted, single line: `"hello"`. Supported escapes: `\n`, `\t`, `\r`, `\"`, `\\`; any other backslash sequence is kept literally |
| Newlines | Significant — they terminate statements |

## 3. Values and types

| Type | Literal examples | Notes |
| --- | --- | --- |
| `null` | `null` | Absence of a value |
| Integer | `42`, `-7` | 64-bit signed |
| Float | `3.14`, `-0.5` | IEEE 754 double precision |
| String | `"text"` | Immutable sequence of characters |
| Bool | `true`, `false` | Result of comparisons and logic |
| Array | `[1, "two", 3.0]` | Ordered, zero-indexed, mixed types allowed |
| Dict | `{ name: "Koronu", visits: 42 }` | String keys; literal keys are bare identifiers, dynamic keys via `d["key"]` |

**Truthiness** — every value can be used in a condition:

| Value | Truthy? |
| --- | --- |
| `null` | no |
| `false` | no; `true` | yes |
| Integer `0` | no; anything else | yes |
| Float `0.0` | no; anything else | yes |
| Empty string `""` | no; otherwise | yes |
| Empty array / empty dict | no; otherwise | yes |

**Display formatting** (used by `print`, `str()` and text concatenation):
booleans render as `true`/`false`, `null` as `null`, arrays as `[1, 2, 3]`,
dicts as `{key: value}` — **dict iteration order is not deterministic**, and
strings inside arrays/dicts are shown without quotes. A float with no
fractional part prints with one decimal (`3.0`), otherwise in its shortest
round-trip form (`2.5`).

## 4. Variables — the keyword system

This is the language's signature feature. A variable is declared with a
**custom keyword that you choose**:

```text
num >> pi = 3.14
```

- `num` is the **keyword**; `pi` is the variable's **name**.
- The keyword is the variable's real identity: you read it, re-assign it and
  pass it around **through its keyword**, not its name. The name is a
  human-readable label (it is stored, but never used for lookup).
- Each keyword may be declared **only once per program**; a second
  `num >> ...` is a parse error (`variable keyword 'num' already used`).
  Keywords used by `for` loops do not reserve their keyword.

```text
num >> pi = 3.14
print(num)       # 3.14  <- by keyword
print(pi)        # pi    <- the name is NOT a variable; an unknown bare
                 #         word prints as the word itself (see section 5)
```

**Multiple declarations in one statement** use a block and store a dict under
the keyword:

```text
cfg >> settings = { a: 1, b: 2 }    # one variable, keyword cfg
box >> {
    width = 80,
    height = 24
}
print(box.width)     # 80  - a dict is stored under the keyword box
```

**Assignment** goes through the keyword, including compound forms:

```text
num >> total = 10
num = 30          # plain assignment
num += 5          # compound: += -= *= /= %=
num[0] = 1        # index assignment (arrays and dicts)
num.field = 2     # dot assignment (dicts only)
```

Assigning to a keyword that was never declared is a runtime error
(`cannot assign to undefined variable 'x'`). Arrays cannot grow by
assignment; use `array.push`.

## 5. Printing: `print(...)`

`print` is special-cased by the lexer: the raw text between the parentheses
(single line; nested parentheses allowed) is captured before parsing. Then:

1. **Expression mode** — if the whole text parses as exactly one expression,
   it is evaluated and the value is printed:

   ```text
   print(2 + 3)          # 5
   print("hello")        # hello   (string literal, no quotes in output)
   print(some_array)     # [1, 2, 3]
   ```

2. **Raw-text mode** — otherwise the text is printed almost as written:
   split on whitespace, and **any word that matches a variable keyword is
   replaced by that variable's value**:

   ```text
   name >> who = "Koronu"
   print(hello world)      # hello world
   print(hello who)        # hello Koronu
   ```

Because of the forgiving raw-text mode, typos do not crash —
`print(nmae)` simply prints `nmae`. This is by design, not a bug.

A trailing literal `\n` in the raw text is treated as optional decoration and
stripped (`print(Hello\n)` prints just `Hello`; a newline ends every `print`
anyway). Inside a *string literal* the `\n` is a real escape:
`print("Hello\n")` prints `Hello` followed by an extra empty line.

## 6. Input: `ask(...)`

`ask` is an expression (usable anywhere a value is needed). It prints the
prompt — rendered like raw-text mode above, with keyword interpolation — and
reads one line from stdin:

```text
name >> who = ask(what is your name)
print(hello name)
```

The input line is **auto-typed**: if it looks like an integer it becomes an
Integer, else if it looks like a float it becomes a Float, otherwise it stays
a String. Reading at end-of-input yields an empty string.

## 7. Operators

Precedence, from highest to lowest:

| Level | Operators | Behaviour |
| --- | --- | --- |
| Postfix | `(...)` calls, `[i]` indexing, `.key` dot access | left to right |
| Unary | `-x`, `NOT x` | numeric negation; logical negation via truthiness |
| Multiplicative | `*` `/` `%` | |
| Additive | `+` `-` | |
| Relational | `==` `!=` `<` `>` `<=` `>=` | |
| Logical | `AND`, `OR` | short-circuit on truthiness |

Parentheses group as usual: `(1 + 2) * 3` is `9`.

Arithmetic rules:

- Integer with integer stays integer; any float operand produces a float.
- `/` between two integers **truncates**: `7 / 2` is `3`, `-7 / 2` is `-3`.
  Use a float operand (`7.0 / 2` is `3.5`) for exact division.
- `%` is the remainder (`7 % 3` is `1`, `7.5 % 2` is `1.5`).
- Division (or modulo) by zero is a runtime error.
- If either operand of `+` is a string, `+` **concatenates text** using the
  display formatting of both values: `"n=" + 5` is `"n=5"`, `5 + "x"` is `"5x"`.

Comparisons:

- `==` / `!=` work between any values; values of different types are simply
  unequal (`1 == "1"` is `false`).
- `<` `>` `<=` `>=` work on integers, floats (mixed freely) and strings
  (lexicographic).

Logical operators are the uppercase words `AND`, `OR`, `NOT` and
short-circuit on truthiness:

```text
if user_is_admin AND NOT is_banned { print(access granted) }
```

## 8. Control flow

Braces are always required around bodies. Conditions are any expression,
interpreted by truthiness.

**if / else if / else**

```text
if x > 10 {
    print(big)
} else if x > 5 {
    print(medium)
} else {
    print(small)
}
```

**while** — pre-test loop:

```text
num >> n = 3
while num > 0 {
    print(num)
    num -= 1
}
```

**do-while** — post-test loop, body runs at least once:

```text
do {
    print(runs at least once)
} while false
```

**for** — numeric range loop; the range is **inclusive on both ends** and
`step` is optional (default `1`; a negative step counts down):

```text
for >> i = 1 to 4 { print(i) }            # 1 2 3 4
for >> i = 0 to 10 step 2 { print(i) }    # 0 2 4 6 8 10
for >> i = 10 to 1 step -3 { print(i) }   # 10 7 4 1
```

The loop variable exists inside the loop body (again referenced by its
keyword) and does not leak outside.

**break** and **continue** work inside all three loop forms; using them
outside a loop is a runtime error.

## 9. Functions

Functions are declared with `func >>`:

```text
func >> fib(n) {
    if n < 2 {
        return n
    }
    return fib(n - 1) + fib(n - 2)
}

print(fib(10))    # 55
```

- `return` hands back a value; a function without a `return` yields `null`.
- **Parameters are referenced by their names** inside the body (parameter
  names behave as keywords bound for the duration of the call).
- Arity is checked at call time: calling with the wrong number of arguments
  is a runtime error (`function 'f' expects 2 argument(s), got 1`).
- **Scoping is snapshot-based:** a call sees a snapshot of the global
  environment. Globals are readable inside functions, but assignments made
  inside the call do not survive it:

  ```text
  num >> counter = 0
  func >> bump() {
      num = num + 1    # modifies the snapshot
      return num       # 1 on the first call
  }
  print(bump())        # 1
  print(num)           # 0  <- the global is untouched
  ```

- There are no closures, no nested function declarations and no
  function values: functions are a flat, program-level registry.
- Recursion is supported up to a **maximum call depth of 256**; exceeding it
  is a runtime error (`maximum call depth (256) exceeded`).

## 10. Native declarations

`native >> name(params)` binds a name to a function implemented inside the
interpreter (Rust). Inside library modules the declaration is prefixed
automatically with the module name (see section 11). Using a name that has no
native implementation is a runtime error:

```text
native >> now()        # inside lib/datetime.kst this becomes datetime.now
```

## 11. Modules and `import`

`import math` loads `lib/math.kst` and registers everything it defines under
the module name:

- functions and natives become `math.add`, `math.sqrt`, ...
- variables become qualified keywords: `math.pi`
- native declarations inside the module resolve against `module.native_name`

Calls use dot syntax: `math.add(2, 3)`. Imported constants work in
expressions too: `if math.pi > 3 { ... }` (dot access falls back to the
qualified keyword lookup). Dicts accessed through a *variable's* keyword use
the same dot syntax — `d.key` on a dict value — so `math.pi` (module
constant) and `d.key` (dict field) are distinguished by what the left side
resolves to.

**Library search order** — the first directory that contains `<name>.kst`
wins:

1. `<directory of the running script>/lib/`
2. `$KORONUSCRIPT_LIB` (if set, a directory)
3. `./lib/` relative to the current working directory
4. `/usr/local/share/koronuscript/lib` (system install from `install.sh`)
5. `/data/data/com.termux/files/usr/share/koronuscript/lib` (Termux)

A missing module is a runtime error listing every location that was searched.

## 12. Built-in functions

Available everywhere, no import needed:

| Function | Result |
| --- | --- |
| `int(x)` | Integer: truncates a float (`int(3.9)` is `3`) or parses a numeric string |
| `float(x)` | Float: converts an integer or parses a numeric string |
| `str(x)` | String: the display formatting of any value |
| `len(x)` | Integer: character count of a string, element count of an array, entry count of a dict (unsupported types are a runtime error) |

## 13. Errors

Three stages, all reported to stderr with exit code 1:

1. **Lex errors** — e.g. an unterminated block comment or bad character.
2. **Parse errors** — e.g. a missing `{` or a reused keyword. All lex/parse
   errors of a program are collected and reported together in one list.
3. **Runtime errors** — e.g. division by zero, array index out of bounds,
   unknown function, `break` outside a loop. The first runtime error aborts
   the program. Errors that occur inside `import` are reported with the
   module name as prefix.

Runtime errors carry line/column information where available.

## 14. Grammar sketch

Informal EBNF of the statement and expression grammar:

```ebnf
program    = statement*
statement  = print_stmt | var_decl | assign | if_stmt | while_stmt
           | do_while_stmt | for_stmt | func_decl | native_decl
           | import_stmt | return_stmt | "break" | "continue"
           | expr_stmt

print_stmt  = "print" "(" raw_text ")"        (* special-cased in the lexer *)
var_decl    = ident ">>" ident "=" expr       (* ident = your keyword *)
            | ident ">>" "{" ident "=" expr (("," | newline) ident "=" expr)* "}"
assign      = ident ("=" | "+=" | "-=" | "*=" | "/=" | "%=") expr
            | ident "." ident "=" expr | ident "[" expr "]" "=" expr
if_stmt     = "if" expr "{" statement* "}" ("else" if_stmt | "else" "{" statement* "}")?
while_stmt  = "while" expr "{" statement* "}"
do_while    = "do" "{" statement* "}" "while" expr
for_stmt    = "for" ">>" ident "=" expr "to" expr ("step" expr)? "{" statement* "}"
func_decl   = "func" ">>" ident "(" params? ")" "{" statement* "}"
native_decl = "native" ">>" ident "(" params? ")"
import_stmt = "import" ident
return_stmt = "return" expr?

expr        = or_expr
or_expr     = and_expr ("OR" and_expr)*
and_expr    = not_expr ("AND" not_expr)*
not_expr    = "NOT" not_expr | comparison
comparison  = additive (("==" | "!=" | "<" | ">" | "<=" | ">=") additive)*
additive    = multiplicative (("+" | "-") multiplicative)*
multiplicative = unary (("*" | "/" | "%") unary)*
unary       = "-" unary | postfix
postfix     = primary ("(" args? ")" | "[" expr "]" | "." ident)*
primary     = literal | ident | ask_expr | array_lit | dict_lit | "(" expr ")"
array_lit   = "[" expr ("," expr)* "]"
dict_lit    = "{" ident ":" expr ("," ident ":" expr)* "}"
ask_expr    = "ask" "(" raw_text ")"
```

## 15. Known quirks and limitations

Documented on purpose — they are part of the experiment:

- **Keywords are the variables.** Using a variable's *name* never works; the
  name is only a label. Most surprising errors in Koronuscript come from this.
- **Unknown bare words never error.** `print(gretign)` prints `gretign`;
  a misspelled variable in raw print text silently prints as a word.
- **Functions cannot mutate globals** (snapshot scoping) and there are no
  closures or function values.
- **No negative indexing** for arrays; index access out of range is an error,
  never a wrap-around.
- **Dicts have non-deterministic key order** (Rust `HashMap`), both when
  printed and in `json.stringify` output.
- **Integers are 64-bit but `array.sort` on mixed int/float arrays converts
  through f64** (pure integer arrays keep full precision).
- **`os.remove` deletes directories recursively** — treat it with care.
- **No division-exactness escape hatch** other than using float operands;
  `1e6`-style exponents and `.5`-style fractions are not lexed.
- **Single-line strings and single-line `print(...)`/`ask(...)` texts** — a
  real newline inside them terminates the statement.
- **No REPL, no formatter, no LSP, no package manager** — the CLI is the
  whole toolchain.
