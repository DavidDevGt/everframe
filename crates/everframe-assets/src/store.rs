// SPDX-License-Identifier: MPL-2.0
use crate::image::{decode_png, Limits};
use crate::AssetError;
use everframe_render::Sprite;
use std::collections::HashMap;
use std::fs;

/// Reference to an image in an [`ImageStore`]. Copyable; becomes stale (and
/// [`ImageStore::get`] returns `None`) once the image is released, even if its
/// slot is reused by another image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageHandle {
    index: u32,
    generation: u32,
}

struct Entry {
    sprite: Sprite,
    refs: u32,
    key: String,
}

#[derive(Default)]
struct Slot {
    generation: u32,
    entry: Option<Entry>,
}

/// Small explicit image cache: load once, share by handle, release when done.
///
/// Loading and releasing allocate and are meant for load screens, **not** the
/// frame loop. [`get`](Self::get) is an index lookup and never allocates.
/// Identical keys (canonical file path, or the caller's key for in-memory data)
/// share one decoded image; each `load` adds a reference and each `release`
/// removes one; the pixels are freed with the last reference.
pub struct ImageStore {
    limits: Limits,
    slots: Vec<Slot>,
    free: Vec<u32>,
    by_key: HashMap<String, ImageHandle>,
}

impl Default for ImageStore {
    fn default() -> Self {
        Self::new(Limits::default())
    }
}

impl ImageStore {
    /// Creates an empty store that enforces `limits` on every load.
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            slots: Vec::new(),
            free: Vec::new(),
            by_key: HashMap::new(),
        }
    }

    /// Loads a PNG file, or adds a reference if the same file is already loaded.
    /// Different spellings of one path (`a/../a/x.png`, symlinks) share one image.
    ///
    /// # Errors
    /// [`AssetError`]; on error nothing is stored.
    pub fn load(&mut self, path: &str) -> Result<ImageHandle, AssetError> {
        let io = |source| AssetError::Io {
            path: path.to_string(),
            source,
        };
        let canonical = fs::canonicalize(path).map_err(io)?;
        let key = canonical.to_string_lossy().into_owned();
        if let Some(h) = self.retain_key(&key) {
            return Ok(h);
        }
        let len = fs::metadata(&canonical).map_err(io)?.len();
        if len > self.limits.max_file_bytes {
            return Err(AssetError::FileTooLarge {
                name: path.to_string(),
                bytes: len,
                max: self.limits.max_file_bytes,
            });
        }
        let bytes = fs::read(&canonical).map_err(io)?;
        let sprite = decode_png(path, &bytes, &self.limits)?;
        Ok(self.insert(key, sprite))
    }

    /// Like [`load`](Self::load) for PNG bytes already in memory (for example
    /// `include_bytes!`). `key` identifies the image for sharing; keep it
    /// distinct from file paths.
    ///
    /// # Errors
    /// [`AssetError`]; on error nothing is stored.
    pub fn load_memory(&mut self, key: &str, bytes: &[u8]) -> Result<ImageHandle, AssetError> {
        if let Some(h) = self.retain_key(key) {
            return Ok(h);
        }
        if bytes.len() as u64 > self.limits.max_file_bytes {
            return Err(AssetError::FileTooLarge {
                name: key.to_string(),
                bytes: bytes.len() as u64,
                max: self.limits.max_file_bytes,
            });
        }
        let sprite = decode_png(key, bytes, &self.limits)?;
        Ok(self.insert(key.to_string(), sprite))
    }

    /// The image, or `None` if the handle is stale. No allocation.
    pub fn get(&self, handle: ImageHandle) -> Option<&Sprite> {
        self.entry(handle).map(|e| &e.sprite)
    }

    /// Removes one reference. Returns `true` when this freed the image
    /// (its pixels are dropped and the handle goes stale); `false` if other
    /// references remain or the handle was already stale.
    pub fn release(&mut self, handle: ImageHandle) -> bool {
        let Some(slot) = self.slots.get_mut(handle.index as usize) else {
            return false;
        };
        let Some(entry) = slot
            .entry
            .as_mut()
            .filter(|_| slot.generation == handle.generation)
        else {
            return false;
        };
        entry.refs -= 1;
        if entry.refs > 0 {
            return false;
        }
        if let Some(dead) = slot.entry.take() {
            self.by_key.remove(&dead.key);
        }
        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(handle.index);
        true
    }

    /// Number of distinct images currently loaded.
    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    /// True when no image is loaded.
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    /// Bytes of pixel memory held by loaded images.
    pub fn pixel_bytes(&self) -> usize {
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .map(|e| e.sprite.pixels().len() * 4)
            .sum()
    }

    fn entry(&self, h: ImageHandle) -> Option<&Entry> {
        let slot = self.slots.get(h.index as usize)?;
        if slot.generation == h.generation {
            slot.entry.as_ref()
        } else {
            None
        }
    }

    fn retain_key(&mut self, key: &str) -> Option<ImageHandle> {
        let h = *self.by_key.get(key)?;
        let entry = self.slots.get_mut(h.index as usize)?.entry.as_mut()?;
        entry.refs += 1;
        Some(h)
    }

    fn insert(&mut self, key: String, sprite: Sprite) -> ImageHandle {
        let entry = Entry {
            sprite,
            refs: 1,
            key: key.clone(),
        };
        let index = match self.free.pop() {
            Some(i) => i,
            None => {
                self.slots.push(Slot::default());
                (self.slots.len() - 1) as u32
            }
        };
        let generation = self.slots.get(index as usize).map_or(0, |s| s.generation);
        if let Some(slot) = self.slots.get_mut(index as usize) {
            slot.entry = Some(entry);
        }
        let handle = ImageHandle { index, generation };
        self.by_key.insert(key, handle);
        handle
    }
}
