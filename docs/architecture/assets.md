# Assets and resources

Covers PRD §6.5. Status: **PNG images implemented in 0.2-dev** ([ADR-0010](decisions/0010-png-decoding-with-png-crate.md)); everything else below is still a proposal.

## Implemented (0.2-dev)

- `decode_png(name, bytes, &Limits) -> Sprite`: grayscale, gray+alpha, RGB, RGBA and indexed (with `tRNS`), any bit depth, interlaced or not; 16-bit reduced to 8; output is straight-alpha `0xAARRGGBB`. Header is checked against `Limits` (default 4096 per side, 4 Mpixel, 16 MiB file) **before** pixel memory is allocated.
- `ImageStore`: `load(path)` / `load_memory(key, bytes)` return an `ImageHandle` (index + generation). Same canonical file path or key shares one decoded image (reference count); `release` frees the pixels with the last reference and makes every copy of the handle stale; `get` is a lookup with no allocation. Load and release allocate: do them outside the frame loop.
- `AssetError` names the file, the cause and a suggestion; bad files never panic.
- Spritesheets are regular grids (`Spritesheet::new(sprite, frame_w, frame_h)`); a descriptor file, bitmap-font atlases, archives and hot reload are not implemented.

## Requirements

- Load textures and spritesheets.
- Reuse shared resources; **no duplicate loads of identical resources** (cache by normalized path or content hash).
- Explicit release.
- Format validation and understandable errors.
- Open, documented formats.

## Candidate formats

| Type | Candidates | Notes |
|---|---|---|
| Image | PNG (primary); QOI as an option | Decide between a dependency and an in-house decoder (ADR) |
| Spritesheet | PNG + text descriptor (RON/TOML/JSON) | Descriptor with regions and animations |
| Bitmap font | PNG atlas + descriptor | P0 for text |
| Audio | WAV, OGG Vorbis | P1; optional decoders |
| Tilemap | Simple in-house format or Tiled import (TMX/JSON) | P1 |

## Handles

Assets are referenced through typed handles (index + generation) to prevent use-after-free. The high-level API also accepts names (`"hero"`), resolved to handles once.

## Lifecycle

`Load → Validate → Decode → Register in cache → Use → Release`

Errors state: file, expected format, cause and suggestion.

## Security

Decoders treat files as untrusted input: dimension and size limits, overflow checks, fuzzing ([SECURITY.md](../../SECURITY.md)).

## Distribution

Projects must be able to ship assets beside the binary or in an archive (format to be defined in Phase 4). Everything works offline.
