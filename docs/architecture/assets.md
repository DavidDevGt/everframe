# Assets and resources

Covers PRD §6.5. Status: proposal.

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
