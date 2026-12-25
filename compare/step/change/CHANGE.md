# Change: read only some types

A tool that lists the doors of a building doesn't need the 90% of an IFC file that is geometry. Let the caller say which types to keep.

Add `{signature}`:

- `header` is the whole header, as before.
- `entities` holds only the entities where any record has exactly one of `names`. They keep their order, and each keeps all its records. With no names at all, none are kept.
- Left-out entities are still checked. A file that `read_step` refuses is refused with the same error, also when the mistake is in a left-out entity or a number is used twice by left-out ones.
- `find` answers nothing for a left-out entity, and `ids_of_type` doesn't list it.
- `missing_refs` reports what kept entities refer to and no entity in the whole file has. So a reference to a left-out entity isn't missing, and what a left-out entity refers to doesn't matter.

Add `{count}` as well (`{count_name}`): the number of entities that were left out. It is 0 after `read_step`, which otherwise works exactly as it does now.
