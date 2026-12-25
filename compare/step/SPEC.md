# Spec: read a STEP file

Every implementation in this comparison follows this page. It says what goes in, what comes out and what counts as an error, so that a difference in score comes from the language and not from a different job.

## What it is

A STEP file (ISO 10303-21, "clear text encoding") is the text format of IFC and of many CAD exports. It holds numbered records that point at each other:

```text
ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('house.ifc','2026-12-26T09:00:00',(''),(''),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,2.5,-1.E-3));
/* a comment */
#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au\X2\00DF\X0\enwand',$,$,#1,*,.STANDARD.);
ENDSEC;
END-ISO-10303-21;
```

This part reads the text. It doesn't know what a wall is.

## Input

The whole file as bytes.

**Layout.** In this order: `ISO-10303-21;`, then `HEADER;`, zero or more header records each ending in `;`, `ENDSEC;`, then one or more data sections (`DATA;`, zero or more numbered records, `ENDSEC;`), then `END-ISO-10303-21;`. Nothing but blanks may follow.

**Blanks** are spaces, tabs, carriage returns, line feeds and comments (`/*` up to the next `*/`). They may stand between any two tokens, and before the first and after the last. They may not stand inside a token. The tokens are: each of the fixed words above without its `;`, record numbers with their `#`, names, values that aren't lists, and the characters `;` `=` `(` `)` `,`.

**A header record** is a name and a parameter list. **A numbered record** is `#`, a number, `=`, and then either one name and parameter list, or one or more of them side by side inside one pair of brackets, as in `#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));`.

**A name** is an optional `!`, then `A` to `Z` or `_`, then any number of `A` to `Z`, `0` to `9` or `_`.

**A parameter list** is `(`, zero or more values with `,` between them, and `)`.

**A record number** is one or more digits, up to 18446744073709551615.

**Values:**

| Written | Value |
|---|---|
| `$` | `Null` |
| `*` | `Derived` |
| `#12` | `Ref`: a record number |
| `-12`, `+3`, `0` | `Integer`: an optional sign and digits, from -9223372036854775808 to 9223372036854775807 |
| `1.`, `-0.5`, `1.5E-3` | `Real`: an optional sign, one or more digits, `.`, any number of digits, and maybe `E`, an optional sign and one or more digits. The value is the closest 64-bit float, however many digits there are. One too large for that is an error |
| `'text'` | `Text`, decoded as below |
| `.STANDARD.` | `Enum`: a `.`, a name without `!`, and a `.`. The dots are not part of the value |
| `"0AF"` | `Binary`: a `"`, a digit from `0` to `3`, any number of `0` to `9` and `A` to `F`, and a `"`. The quotes are not part of the value |
| `(1.,$)` | `List`: a parameter list |
| `IFCLABEL('x')` | `Typed`: a name, `(`, exactly one value, and `)` |

**Text** runs from one `'` to the next `'` that isn't doubled. Inside it:

| Written | Means |
|---|---|
| `''` | `'` |
| `\\` | `\` |
| `\X\E4` | the character with that number, 00 to FF in two hexadecimal digits: here `ä` |
| `\S\d` | the character whose number is 128 more than the character after `\S\`, which must be from space to `~`: here `ä` |
| `\PA\` | nothing. It says that `\S\` uses the Latin alphabet, which it already does. Any other letter there is `InvalidText` |
| `\X2\58C1\X0\` | UTF-16 code units, four hexadecimal digits each, one or more: here `壁`. Two units may form a surrogate pair |
| `\X4\0001F3E0\X0\` | characters, eight hexadecimal digits each, one or more |
| anything else from space up | itself. It may be written directly in UTF-8 |

Hexadecimal digits are `0` to `9` and `A` to `F`. Carriage returns and line feeds inside text are left out of it.

## Output

A `StepFile`:

- `header`: the header records, in order. Each is a `StepRecord` with a `name` and its `values`.
- `entities`: the numbered records of all data sections, in file order. Each is a `StepEntity` with its `id` and its `records`: one, or several for the bracketed form.

And three functions on it:

- `find(id)`: the entity with that number, or nothing. It must not search the whole file each time.
- `ids_of_type(name)`: the numbers of the entities where any record has exactly this name, in file order, each once.
- `missing_refs()`: every number that some value of an entity refers to, at any depth, but no entity has. Rising, each once.

## Errors

A `StepError` has a `kind` and `at`, the position of a byte counted from 0. Reading stops at the first error in the file.

| Kind | When | `at` |
|---|---|---|
| `UnexpectedEnd` | The input ends too soon, also inside a comment, text or any other token. An input that ends partway through a fixed word is this too | The length of the input |
| `UnexpectedCharacter` | A byte that can't come next | That byte |
| `InvalidNumber` | An integer, real or record number that is too large | Its first byte: the sign, digit or `#` |
| `InvalidText` | A `\` that doesn't start one of the forms above, a number that isn't a character, a surrogate without its partner, a byte below space other than a carriage return or line feed, or bytes that aren't UTF-8 | The `\` that starts the form, or the first byte of the bad character |
| `DuplicateId` | A numbered record whose number was already used | Its `#` |
| `TooDeep` | Lists and typed values nested more than 64 deep. The parameter list of the record is the first level, and the extra brackets of the several-records form don't count | The 65th `(` |

Notes on the edges:

- A fixed word that is spelled wrong is `UnexpectedCharacter` at the first byte that differs. Where two words could come, it is the first byte that fits neither.
- In the header, a name is read as far as it goes and then compared with `ENDSEC`. So `ENDSECX` there is the name of a record.
- A number is read as far as it goes. In `1.5X` the `X` is `UnexpectedCharacter`. In `1.5E` followed by `)`, the `)` is.
- An input that ends right after a number has ended too soon, whatever else is wrong with that number (too large, or already used): `UnexpectedEnd`.
- A `/` that isn't followed by `*` is itself the unexpected character.
- `\S\` takes the next byte whatever it is, so `\S\'` is `§` and doesn't end the text.
- Each `\X2\` or `\X4\` form is checked by itself: a surrogate pair can't be split between two forms. When something is wrong inside one, `at` is the `\` that starts it.
- When a text has something wrong inside it and is also never closed, either error is right: `InvalidText`, or `UnexpectedEnd` at the length of the input.
- Bytes that aren't UTF-8 outside text are `UnexpectedCharacter`, except inside comments, where any bytes may stand.

## Limits

The input is not to be trusted. No input may crash the program, and both the memory and the time it takes must stay in proportion to the size of the input, or close to it. That holds for record numbers that someone picked to make a hash table slow, too.
