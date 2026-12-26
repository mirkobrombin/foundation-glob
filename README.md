# glob

Patterns such as `src/**/*.fn` for paths, and the files that they stand for, for Foundation programs. It is
written in Foundation alone.

- `Parse` reads a `Pattern`, and its `Matches` tells whether it stands for a path. `Matches` does both at once.
- `Files` and `Folders` return what lies below a folder and matches, in order. Folders that cannot hold a match
  are not read.
- A `Set` holds several patterns. One that starts with `!` takes out again what those before it let in.
- `Escape` makes a pattern that stands for a text itself.

| Pattern | Stands for |
| --- | --- |
| `?` | one character |
| `*` | any characters within a part of the path, also a dot at its start |
| `**` | any number of folders, as a whole part of the path |
| `[a-z_]`, `[!a-z_]` | one character of a set, or one that is not in it |
| `{jpg,png}` | one of several patterns, which may hold others |
| `\*` | the star itself |

Paths have strokes between their parts on every system. No pattern takes more time than its length times that
of the path, so patterns from others are safe.

## Use

```
dependency glob ^0.1.0 registry foundation
```

```foundation
import glob
import vec

fn pictures(folder String) Result<vec.Vec<String>, String> {
    const pattern = glob.Parse("**/*.{jpg,png}") else reason {
        return .Err(reason)
    }
    glob.Files(folder, pattern)
}
```

The tests compare 700 patterns with the Rust crate [globset](https://crates.io/crates/globset). `gen` prints them.

## License

MIT OR Apache-2.0.
