# Questions

Answer from the code alone. Use a number, one of the error kinds (such as `InvalidNumber`), or `yes` or `no`.

1. How many levels deep may lists and typed values be nested?
2. Which error kind does the value `1.E999` give?
3. Which error kind does the value `"4F"` give?
4. A file uses `#7` for two entities, and after both of them comes a value that can't be read. Which error kind does it give: the one for the number (write its name), or `UnexpectedCharacter`?
5. In another file the value that can't be read (a stray `&`) comes first, and the second `#7` after it. Which error kind now?
6. The only entity of a file is `#5=A(#5,B((#6)));`. Which number does `missing_refs` report?
7. Does the text written as `'\S\'x'` hold an `x`?
8. How many records does the entity `#1=(A()B()C());` have?
9. Is `.5` read as a number?
10. A file gives its entities in the order `#3`, `#1`, `#2`. Does `find` still find each of them?
