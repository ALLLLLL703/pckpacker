## data struct of pck
┌─────────────────────────────────────────────────────┐
│ HEADER                                              │
│  [4]  magic = 0x43_4B_44_47  ("GDKC" reversed)      │
│  [4]  pack_version  (1 = Godot3, 2 = Godot4)        │
│  [4]  godot_major                                   │
│  [4]  godot_minor                                   │
│  [4]  godot_patch                                   │
│                                                     │
│  ── Godot 4 only ──────────────────────────────     │
│  [4]  pack_flags                                    │
│  [8]  files_base_offset                             │
│  ── Godot 3: 16×[4] reserved (64 bytes) ──          │
├─────────────────────────────────────────────────────┤
│ DIRECTORY                                           │
│  [4]  file_count                                    │
│                                                     │
│  ── repeated file_count times ──                    │
│  [4]  path_len                                      │
│  [N]  path bytes (UTF-8, e.g. "res://icon.png\0")   │
│  [8]  offset  (from start of file data section)     │
│  [8]  size                                          │
│  [16] md5                                           │
│  [4]  flags  (Godot4 only, 0 in Godot3)             │
├─────────────────────────────────────────────────────┤
│ FILE DATA                                           │
│  raw bytes for each file, at their offsets          │
│  (each entry padded to 16-byte alignment)           │
└─────────────────────────────────────────────────────┘
