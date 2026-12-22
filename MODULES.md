# How a module of this crate is written

The toolkit is wrapped in modules, one `#[cxx::bridge]` each. `src/progress.rs` +
`src/progress_shim.{h,cc}` is the smallest complete example; read it first. Core pieces live in
`src/lib.rs` (`Handle<K>`, `Root<K>`, `Container`, `Window`, `App`, `Menu`) and
`src/geometry.rs` (`Point`, `Size`, `Rect`, `Margins`, `Color`).

## Files a module adds

| file | content |
|---|---|
| `src/<mod>.rs` | the `#[cxx::bridge(namespace = "cutefish_rs_<mod>")]` and the safe Rust API |
| `src/<mod>_shim.h` | declarations of the C++ free functions (namespace `cutefish_rs_<mod>`) |
| `src/<mod>_shim.cc` | their definitions |
| `examples/<mod>.rs` | optional: a small program that uses the API (only has to compile) |

Wire it in: `mod <mod>; pub use <mod>::*;` in `src/lib.rs`, and add the `.rs` / `_shim.cc` to the
`BRIDGES` / `SHIMS` lists in `build.rs`. Edit nothing else in the core. If the core lacks
something you need, say so in your report (a one-line `pub(crate)` change is fine, list it).

## cxx facts already established

- Share the C++ types of the core bridge with an alias carrying the namespace attribute:
  `#[namespace = "cutefish::ui"] type View = crate::ffi::View;` (also `Window`, `Application`,
  `Menu`). A plain redeclaration would be a different Rust type.
- C++ `T&` is `Pin<&mut T>`; `std::unique_ptr<T>` is `UniquePtr<T>`; functions that take or
  return raw pointers must be `unsafe fn`.
- Opaque toolkit types you wrap newly (a type that is not a `View`) are declared with
  `#[namespace = "cutefish::ui"] type Foo;`.
- Enums cross as `i32`/`u32` (`static_cast` in the shim); structs cross as plain `f64`/`u32`
  arguments (colours as `Color::argb()`), rebuilt in the shim. Return several values through
  several getters or a `Vec<f64>`.
- A Rust closure the toolkit calls: declare a module-local opaque type in the bridge,
  `extern "Rust" { type StrCallback; fn call_str(cb: &mut StrCallback, text: &str); }`, defined in
  the module as `pub struct StrCallback(Box<dyn FnMut(&str)>)`. In the shim a `rust::Box<T>` is
  move-only but `std::function` must be copyable, so wrap it in a `std::shared_ptr` (see
  `wrap()` in `src/shim.cc`). Every `call_*` function must `catch_unwind` and abort, like
  `call_callback` in `lib.rs`. A module-local namespace avoids clashes with other modules.
- `base::Signal<Args...>` is connected with `signal.connect(fn)`, which returns a
  `base::Subscription` that must be kept (store it in the shim object or leak it deliberately and
  say so).
- The shim downcasts a `View&` with `dynamic_cast` and does nothing when it is not that kind
  (see `as<T>()` in `progress_shim.cc`).

## Ownership and safety rules (important)

1. The toolkit owns views: parent owns child, window owns the root. A new view comes out of the
   shim as `UniquePtr<View>`; the safe layer gives it to its parent with `Handle::child::<Marker>(uptr)`
   (adds it, returns a `Handle<Marker>`), never keeps a second owner.
2. A `Handle<K>` is a non-owning, `Clone`, `!Send` reference with a liveness flag. All calls go
   through `Handle::with(|view| ...)`, which does nothing when the tree is dead. Never cache a raw
   pointer to a view past one call.
3. A view that takes a whole tree as a child (scroll view content, a tab's page, ...) takes a
   `Root<K>`: `let uptr = root.adopt(&owner_handle.alive);` links the tree's liveness to the owner.
   If the slot can be replaced, call `crate::replace_slot(&owner_handle, "slot-name", root.alive())`
   first, so the old child's handles go dead. Pass the result of `adopt` to the shim.
4. A view whose pointer a toolkit class keeps (for example `HeaderBackdrop(ScrollView*)`) is a
   lifetime hazard: document it, and enforce what you can in the Rust types.
5. Non-view objects the toolkit owns through a `unique_ptr` (dialogs, file choosers, ...) are
   wrapped as an RAII Rust struct owning a `UniquePtr<T>` and an `Alive` flag; callbacks they hold
   must not outlive them.
6. Everything is single-threaded. Nothing is `Send`.
7. No `unsafe` without a `// SAFETY:` comment saying why it holds.

## Rust API style

- Methods take `&self` on handles, logical pixels as `f64`, `&str` for text, the crate's
  `Point/Size/Rect/Margins/Color` for value types, closures `impl FnMut(..) + 'static` for
  callbacks (`on_*` for std::function members and Signals).
- Constructors on containers: `impl<K: Container> Handle<K> { pub fn text_field(&self) -> Handle<TextField> }`.
  A view that is a container gets `impl Container for Marker {}`.
- Doc comments paraphrase the header comments, they are the user's documentation.
- Cover every public member of the assigned headers that a user of the toolkit can use,
  including getters. Skip only internal or test-only hooks, and list each skip with the reason in
  your report. Names must not collide with other modules' public items: run
  `grep -rhE "pub (struct|enum|fn|trait|mod)" src` before you finish.

## Verifying (nothing can be linked or run here: no compositor, no built toolkit)

Work in your own copy of the crate and your own target dir:

```sh
cp -r /home/claude/cutefish-toolkit-rs /home/claude/work/<mod> && cd /home/claude/work/<mod>
export CUTEFISH_TOOLKIT_INCLUDE=/tmp/claude-0/-home-claude/c3baeac6-471c-56d7-862b-edb18d0df9e7/scratchpad/tk/cutefish-toolkit-main/src
export CARGO_TARGET_DIR=/tmp/target-<mod>
cargo check --all-targets      # must finish with no warnings and no errors
```

`cargo check` runs `build.rs`, which compiles the C++ shim against the real toolkit headers, so
it catches wrong signatures. Do not write tests that need to link the toolkit. Read the real
headers (same path as `CUTEFISH_TOOLKIT_INCLUDE`) for exact signatures and semantics, and the
`.cpp` files when a header comment is not enough.
