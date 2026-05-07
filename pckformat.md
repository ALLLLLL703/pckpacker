# Godot PCK File Format

## Overview

A PCK (Pack) file is Godot's virtual filesystem archive. It maps `res://` paths to raw byte
blobs. The engine mounts it at startup and treats its contents as real files on disk.

- Encoding: **little-endian** throughout
- No built-in compression (files are stored raw)
- No built-in encryption (unless `PACK_FILE_ENCRYPTED` flag is set per entry)
- Three versions: V1, V2, V3

---

## Magic Bytes

Every PCK starts with a 4-byte magic number:

```
47 44 50 43  →  "GDPC"
```

---

## Common Header Prefix (all versions)

| Offset | Size | Type | Field         |
|--------|------|------|---------------|
| 0      | 4    | u32  | magic         |
| 4      | 4    | u32  | pack_version  |
| 8      | 4    | u32  | godot_major   |
| 12     | 4    | u32  | godot_minor   |
| 16     | 4    | u32  | godot_patch   |

After byte 20 the layout diverges by version.

---

## Version 1 (Godot 3.x early)

| Offset | Size | Type     | Field       |
|--------|------|----------|-------------|
| 20     | 64   | [u8; 64] | reserved    |
| 84     | 4    | u32      | file_count  |
| 88     | ...  | entries  | directory   |

- Total header before first entry: **88 bytes**
- No `pack_flags`, no `file_base_offset`, no `dir_offset`
- Entry `flags` field is absent (always treated as 0)

---

## Version 2 (Godot 3.x late / 4.x early)

| Offset | Size | Type     | Field            |
|--------|------|----------|------------------|
| 20     | 4    | u32      | pack_flags       |
| 24     | 8    | u64      | file_base_offset |
| 32     | 64   | [u8; 64] | reserved         |
| 96     | 4    | u32      | file_count       |
| 100    | ...  | entries  | directory        |

- Total header before first entry: **100 bytes**
- Entry `flags` field is present (4 bytes per entry)

---

## Version 3 (Godot 4.x current)

| Offset | Size | Type     | Field            |
|--------|------|----------|------------------|
| 20     | 4    | u32      | pack_flags       |
| 24     | 8    | u64      | file_base_offset |
| 32     | 8    | u64      | dir_offset       |
| 40     | 36   | [u8; 36] | reserved         |
| 76     | ...  | gap?     | optional extra   |
| ???    | 4    | u32      | file_count       |
| ???    | ...  | entries  | directory        |

- Fixed header size: **76 bytes**
- `file_count` and directory live at `dir_offset`, **not** at byte 76
- For a standard freshly-written PCK: `dir_offset == 76`, so `file_count` is at byte 76
- For a self-contained executable (PCK embedded in binary): `dir_offset` can be much larger

---

## `pack_flags` (header field, V2+)

| Bit | Constant            | Meaning                                              |
|-----|---------------------|------------------------------------------------------|
| 1   | `PACK_REL_FILEBASE` | Entry offsets are relative to `file_base_offset`     |

All other bits are reserved and should be 0.

---

## Directory Entry (per file)

| Size       | Type      | Field    | Notes                                      |
|------------|-----------|----------|--------------------------------------------|
| 4          | u32       | path_len | includes the null terminator               |
| path_len   | [u8]      | path     | UTF-8 string + `\0`, e.g. `res://icon.png\0` |
| 8          | u64       | offset   | absolute, or relative if PACK_REL_FILEBASE |
| 8          | u64       | size     | byte count of the data blob                |
| 16         | [u8; 16]  | md5      | MD5 checksum of the data blob              |
| 4          | u32       | flags    | **V2+ only** — see entry flags below       |

Entry byte size formula:
```
entry_size = 4 + path.len() + 1 + 8 + 8 + 16 + 4
           = path.len() + 41        (V2/V3)
           = path.len() + 37        (V1, no flags field)
```

---

## Entry `flags` (V2+)

| Bit | Constant               | Meaning                          |
|-----|------------------------|----------------------------------|
| 0   | `PACK_FILE_REMOVAL`    | Removal marker — skip this entry |
| 1   | `PACK_FILE_ENCRYPTED`  | Data blob is encrypted           |

Normal files have `flags = 0`.

---

## Data Section

After the directory, each file's data blob is written at its declared `offset`.
Every blob is padded to **16-byte alignment**:

```
align16(n) = (n + 15) & !15
```

Padding bytes are zeros.

---

## Offset Arithmetic (writing a new V3 PCK)

```
header_size      = 76
file_count_size  = 4
dir_size         = sum of entry_size for each file
data_start       = align16(76 + 4 + dir_size)

file_base_offset = data_start   (set this in the header)
dir_offset       = 76           (directory starts right after the fixed header)

first_file_offset = data_start
next_file_offset  = align16(prev_offset + prev_size)
```

---

## Minimal V3 PCK Example

One file: `res://icon.png`, 100 bytes.

```
path string = "res://icon.png\0"  →  15 bytes
entry_size  = 4 + 15 + 8 + 8 + 16 + 4 = 55 bytes
dir_size    = 55
data_start  = align16(76 + 4 + 55) = align16(135) = 144

Byte layout:
  0   magic           [47 44 50 43]
  4   pack_version    [03 00 00 00]
  8   godot_major     [04 00 00 00]
  12  godot_minor     [05 00 00 00]
  16  godot_patch     [01 00 00 00]
  20  pack_flags      [00 00 00 00]
  24  file_base_offset [90 00 00 00 00 00 00 00]  (= 144)
  32  dir_offset      [4C 00 00 00 00 00 00 00]  (= 76)
  40  reserved        [00 * 36]
  76  file_count      [01 00 00 00]
  80  entry[0]:
        path_len      [0F 00 00 00]              (= 15)
        path          "res://icon.png\0"
        offset        [90 00 00 00 00 00 00 00]  (= 144)
        size          [64 00 00 00 00 00 00 00]  (= 100)
        md5           [16 bytes]
        flags         [00 00 00 00]
  135 padding         [00 * 9]                   (align to 144)
  144 data            [100 bytes of icon.png]
  244 end
```

---

## Self-Contained Executable (PCK embedded in binary)

Godot can append a PCK to the end of the game executable. In that case:

- The PCK magic `GDPC` appears near the end of the file
- `dir_offset` is an absolute offset into the combined file
- The engine searches for the magic at the end of the binary at startup
- Your tool should always seek to `dir_offset` to find `file_count`, never assume it is at byte 76

---

## Where File Data Lives — Per Version

This is the most important thing to get right when reading or writing a PCK.
The data blobs are **not** stored inside the directory entries — the entries only
describe them. The actual bytes live somewhere after the directory.

---

### V1 — Fixed layout, data immediately after directory

```
[0 ........... 87]  header  (magic + version + godot version + 64 reserved + file_count)
[88 ......... ???]  directory entries  (N entries, each variable-length)
[align16(end) ..]  ← data blob for file 0 starts here
[align16(end) ..]  ← data blob for file 1 starts here
...
```

- The `offset` field in each entry is an **absolute** byte offset from the start of the file.
- There are no flags, so `PACK_REL_FILEBASE` never applies.
- To find where data starts: sum all entry sizes, add 88, then align to 16.

**Formula:**
```
data_start = align16(88 + sum(entry_size for each entry))
entry_size = 4 + path.len() + 1 + 8 + 8 + 16   (no flags field in V1)
           = path.len() + 37
```

---

### V2 — Fixed layout, data immediately after directory, optional relative offsets

```
[0 ........... 99]  header  (magic + version + godot version + pack_flags +
                              file_base_offset + 64 reserved + file_count)
[100 ........ ???]  directory entries
[align16(end) ..]  ← data blob for file 0
[align16(end) ..]  ← data blob for file 1
...
```

- If `pack_flags & PACK_REL_FILEBASE == 0`: entry `offset` is **absolute** from byte 0.
- If `pack_flags & PACK_REL_FILEBASE != 0`: entry `offset` is **relative** to `file_base_offset`.
  - Actual position = `file_base_offset + entry.offset`
  - Godot sets `file_base_offset` = the byte where data starts, and entry offsets start at 0.

**Formula (absolute offsets, the common case):**
```
data_start = align16(100 + sum(entry_size for each entry))
entry_size = path.len() + 41   (includes 4-byte flags field)
```

---

### V3 — Directory at `dir_offset`, data anywhere after it

```
[0 ........... 75]  header  (magic + version + godot version + pack_flags +
                              file_base_offset + dir_offset + 36 reserved)
[dir_offset ...  ]  file_count (u32)
[dir_offset+4 .. ]  directory entries
[align16(end) ..]  ← data blob for file 0
[align16(end) ..]  ← data blob for file 1
...
```

- `dir_offset` tells you where to **seek** before reading `file_count` and entries.
- For a standard PCK written from scratch: `dir_offset == 76`.
- For a PCK embedded in an executable: `dir_offset` can be any large value.
- Same `PACK_REL_FILEBASE` rule as V2 applies.

**Formula (standard PCK, dir_offset == 76):**
```
data_start = align16(76 + 4 + sum(entry_size for each entry))
           = align16(80 + sum(entry_size))
entry_size = path.len() + 41
```

**Reading V3 correctly:**
```
1. Parse the 76-byte fixed header → get dir_offset
2. Seek to dir_offset
3. Read file_count (u32)
4. Read file_count entries
5. For each entry: seek to resolve_offset(entry.offset, &header), read entry.size bytes
```

---

### `resolve_offset` — the function you need for V2 and V3

```rust
fn resolve_offset(entry_offset: u64, header: &PckHeader) -> u64 {
    const PACK_REL_FILEBASE: u32 = 0b10;
    if header.pack_flags & PACK_REL_FILEBASE != 0 {
        header.file_base_offset + entry_offset
    } else {
        entry_offset   // already absolute
    }
}
```

V1 always uses absolute offsets, so `resolve_offset` is a no-op there.

---

### Side-by-side: where does byte 0 of `icon.png` live?

Assume one file: `res://icon.png` (100 bytes), path string = 15 bytes (including `\0`).

| Version | entry_size       | dir ends at        | data_start (aligned) |
|---------|------------------|--------------------|----------------------|
| V1      | 15 + 37 = 52     | 88 + 52 = 140      | align16(140) = **144** |
| V2      | 15 + 41 = 56     | 100 + 56 = 156     | align16(156) = **160** |
| V3      | 15 + 41 = 56     | 80 + 56 = 136      | align16(136) = **144** |

V3 has a smaller fixed header (76 bytes vs 100) so despite having the same entry format
as V2, the data often starts earlier.

---

## Version Comparison Table

| Feature              | V1  | V2  | V3  |
|----------------------|-----|-----|-----|
| pack_flags           | no  | yes | yes |
| file_base_offset     | no  | yes | yes |
| dir_offset           | no  | no  | yes |
| entry flags field    | no  | yes | yes |
| header size (bytes)  | 88  | 100 | 76  |
| Godot era            | 3.x early | 3.x late / 4.x early | 4.x current |
