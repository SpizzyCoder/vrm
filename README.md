# vrm
Small cross-platform CLI for deleting files and directories.

`vrm` is destructive: no prompt, no dry-run, no trash/recycle bin.

## Usage
```text
vrm [OPTIONS] <PATHS>...
```

Options:
- `-v`, `--verbose` print each entry before deletion
- `-q`, `--quiet` suppress normal stdout (errors still go to stderr)
- `--help`, `--version`

Notes:
- At least one path is required.
- `--verbose` and `--quiet` cannot be used together.
- Deletion is best-effort: processing continues after per-path errors.

## Symlinks
- Uses `symlink_metadata`.
- Directory walk does not follow links (`follow_links(false)`, `follow_root_links(false)`).
- Symlinks are deleted as entries; targets are not traversed.

## Exit Codes
- `0`: no runtime errors
- `1`: one or more runtime errors (partial success possible)

## Examples
```bash
vrm ./build.log
vrm ./dist ./tmp/cache ./old-output.txt
vrm --verbose ./target/debug/tmp-artifacts
vrm --quiet ./generated
vrm "C:\Users\me\My Folder\temp file.txt"
```
