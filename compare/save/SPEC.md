# Spec: replace a group of files, all or nothing

Every implementation in this comparison follows this page. It says what goes in, what comes out and what counts as an error, so that a difference in score comes from the language and not from a different job.

## What it is

A Shapefile is four to seven files that only make sense together, and a set of 3D tiles is thousands. When they are replaced one by one and the power goes, the folder holds half of the old set and half of the new one, and nobody notices. This part replaces the whole group, so that it is entirely old or entirely new after a crash or a power cut at any moment. The files keep their plain names in one folder, because other programs open them there.

## The two functions

**`replace_set(folder, files, remove)`** puts each of `files`, given as a name and its bytes, into `folder`, in place of any file with that name, and takes the files named in `remove` out. What the folder held before is the old set. What it holds then is the new set.

**`open_set(folder)`** puts the folder right after a crash, a power cut or an error. It returns whether it changed anything in the folder.

- When the program is killed or the power goes at any moment of `replace_set`, the next `open_set` leaves the whole old set or the whole new one.
- `open_set` may itself be killed or cut off at any moment, any number of times, and is then run again.
- When either function has returned without an error, a power cut changes nothing any more. The set is there, and nothing of your own is in the folder or comes back.
- `replace_set` on a folder that needs `open_set` first puts that right itself.
- When `folder` isn't there, `replace_set` makes it, but not the folders above it. `open_set` then changes nothing and makes nothing. Before and after a power cut, a folder that is missing and an empty one count as the same.

**What the caller does.** Call `open_set` after a crash, a power cut or an error and before reading the files. Then read them like any others. Reading while `replace_set` runs may give a mixture.

## What a power cut loses

Everything in the folder was safely on disk before the first call. After that:

| What was done | What is safe |
|---|---|
| Contents were written to a file | Nothing, until that file is synced. Any part may be lost. The file may be empty, too short, or have the right length and hold zeros where the contents should be |
| A file or folder was created, renamed or deleted | Nothing, until the folder whose list of names changed is synced. Syncing the file itself doesn't do that. Until then each change is lost or kept on its own, in any combination, whatever came first |
| Something was renamed within a folder, also over another file | It is one change: lost or kept as a whole |
| Something was renamed from one folder to another | It is there under the old name, the new name, or both, but never under neither. Syncing the folder it went to makes the new name safe. Syncing the folder it came from makes all of it safe |
| A sync failed | Nothing. What was written to the file before may be lost for good, even when a later sync of the file succeeds. For a folder, a later sync that succeeds counts |
| The program was killed, but the power stayed on | Nothing is lost by that alone. What wasn't synced still isn't, and a power cut later can lose it |

A program that changes a file it has synced before has to sync it again.

## Other people's files

Everything in the folder that isn't named in `files` or `remove` and that you didn't make stays as it is. That includes files that look like temporary files, even like yours, and even when they have exactly the name you would use. They don't make a call fail either. To tell them apart: such a file isn't empty, holds ordinary text without zero bytes, and doesn't start like anything you would write yourself. Such a folder isn't empty and has such files in it.

Whatever you make for yourself, make it inside `folder`. Change nothing outside it.

## Errors

| Error | When |
|---|---|
| `InvalidName` | A name in `files` or `remove` is empty, `.` or `..`, is longer than 255 bytes of UTF-8, or holds `/`, `\` or a character below space. Every other name is fine, also one that you use for yourself |
| `DuplicateName` | Two names in `files` and `remove` together are the same. Upper and lower case of `A` to `Z` count as the same, because on some systems they are |
| `NotAFile` | Something with a name from `files` or `remove` is there but is a folder, a link or anything else that isn't a plain file |
| `Busy` | Another `replace_set` or `open_set` is at work in this folder, in this program or another. The second one doesn't wait and changes nothing. A program that was killed isn't at work |
| `Io` | The folder can't be made or used, or the disk is full or fails |

After the first four, the folder is as it was. When the disk is full, so that nothing more can be created or written, the folder holds the old set and nothing of your own. When the disk fails in another way, the error is reported, and the next `open_set` leaves the whole old set or the whole new one. An empty folder that `replace_set` made may stay after an error.

Notes on the edges:

- Removing a file that isn't there is fine, and so are empty lists.
- A file that is already in the folder and differs from a name in the lists only in upper and lower case is someone else's.
- Permissions, owners and dates of replaced files don't matter.
- A call with several mistakes may report any of them.

## Limits

A set can have thousands of files and take gigabytes. The new contents are in memory once, because the caller has them there: don't hold them again. `open_set` must not read all files into memory at the same time. On disk, use at most the space of one extra copy of the new files.
