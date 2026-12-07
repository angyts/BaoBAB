# Rust quick reference for BaoBaB

## Read signatures first

| Rust | Meaning / familiar analogy |
|---|---|
| let x = 3; | inferred immutable local |
| let mut x = 3; | mutable local |
| let x: u16 = 3; | explicit unsigned 16-bit type |
| fn f(x: u8) -> bool | function with typed argument and return |
| () | unit, like void |
| ! | never returns, e.g. service main loop |
| &T | shared borrow, roughly checked read-only pointer |
| &mut T | exclusive mutable borrow, not an unrestricted C pointer |
| *p | dereference; raw pointer dereference requires unsafe |
| [u8; 4000] | fixed array of 4000 bytes |
| &[u8] | borrowed slice with length |
| &str | borrowed UTF-8 string slice |
| String / Vec<T> | owned growable string / array, normally heap-backed |
| Option<T> | Some(value) or None; no null required |
| Result<T,E> | Ok(value) or Err(error) |
| x? | unwrap success or return compatible failure early |
| x.ok() | convert Result to Option, discarding error |
| x.unwrap() / expect() | panic on failure |
| x as u16 | cast; may truncate, not validation |
| (a,b) | tuple |
| struct | named fields, like C struct |
| enum | tagged union; variants can carry data |
| impl T | methods and associated functions |
| trait | interface/behavior contract |
| impl Trait | opaque concrete type or generic argument depending on position |
| dyn Trait | dynamic dispatch through trait object |
| <T: Trait> | generic constrained by trait |
| <const N: usize> | compile-time numeric generic |
| 'a | lifetime relationship, not a runtime timer |
| Self / self | current type / receiver |
| pub / pub(crate) | public / crate-visible |
| crate:: / super:: | crate root / parent module |
| use foo as bar | import with alias |
| #[derive(...)] | generate trait implementations |
| #[cfg(test)] | compile only in test configuration |
| #[path = "..."] | load module from non-default path |
| #![no_std] | use core rather than standard library; allocation may still be possible |
| macro!(...) | macro invocation, not ordinary function |
| 0..n / 0..=n | exclusive / inclusive range |
| _ | ignore value or catch-all pattern |
| move | move captures into closure |
| |x| x+1 | closure, like JS x => x+1 |

## Expressions and control flow

```rust
let speed = if fast { 10 } else { 2 };
fn twice(x: u32) -> u32 { x * 2 }
match event {
    Some(v) => handle(v),
    None => idle(),
}
```

No semicolon on the final expression means return its value. A semicolon turns it into a statement. match must cover all possible cases; a wildcard can hide newly added cases. if let handles one pattern; let Some(v) = value else { return; }; extracts or exits.

## Ownership in one minute

Assignment of an owned non-Copy value moves it. Borrow with & to inspect without consuming. Borrow with &mut to modify exclusively. Copy types (such as u16) are copied implicitly. Clone explicitly duplicates according to the type's implementation; it is not necessarily cheap. Drop runs when an owned value is destroyed normally, not guaranteed after power loss or abort. Rust lifetimes describe how long references remain valid.

## Bit operations used by input IPC

| Expression | Meaning |
|---|---|
| 1 << 0 | bit zero, value 1 |
| value & 0xff | low eight bits |
| value >> 8 | shift away low byte |
| mask & !0x1ff | bits outside nine allowed bits |
| mask.count_ones() | number of set bits |
| kind \| (mask << 8) | combine event kind and mask |

In a match pattern A | B means either pattern, not a bitwise computation.

## Common methods

is_some/is_none check Option; as_ref borrows its content; take replaces Option with None and returns old content; map transforms a present value; saturating_sub clamps unsigned underflow to zero; min limits a value; len counts elements. core::mem::replace swaps a value and returns the old one.

## Reading warnings

unsafe is a promise that the programmer upheld extra invariants, not a way to disable all Rust checks. Safe Rust does not guarantee correct authorization, correct hardware timing or good cryptography. Search for panic paths, ignored results (let _ = ...), unchecked casts, indexing, locks and blocking calls.

See the Rust Book chapters on ownership, enums, error handling, generics and patterns for the full rules.