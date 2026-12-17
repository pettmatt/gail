# Generic AI Library (GAIL)

Goal-based NPC AI (autonomy on a GOAP core). See **[GUIDE.md](GUIDE.md)** for how the system works: GOAP from first principles, the autonomy loop, module-by-module implementation notes, the JSON configuration reference, and a worked example from the test scene.

Sources:

- [Godot 4 binding docs](https://godot-rust.github.io/book/)
- [Usable types in Rust](https://godot-rust.github.io/book/godot-api/builtins.html)

## Including to environment

The files in `src/` and `src/base/` directory's root should encapsulate the library itself and should contain the files that might need some changes when integrating to a new environment.

### Godot

Make sure to follow [Godot 4 binding setup docs](https://godot-rust.github.io/book/intro/setup.html) for setting up proper Godot Rust environment.
