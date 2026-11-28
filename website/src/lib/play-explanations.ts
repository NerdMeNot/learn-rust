// Hand-written explanations for "Will it compile?" (/play/): one or two sentences on why a
// puzzle's real result happened, for someone who guessed wrong. Everything else in the game
// (the program, its outcome, the compiler's message or the program's output) comes from the
// site's real runs in the extract data; only these sentences are written by hand.
//
// They cover the puzzles whose data has no "why" of its own: every program that compiles and
// runs, and every compile error without an error code (parse errors, denied lints). Gotchas,
// coded errors (src/lib/error-notes.ts) and panics are explained from their data instead.
//
// Keyed by puzzle id: a hash of the program's code as the game shows it (`hash` in
// src/lib/puzzles.ts). Editing a program changes its id, so its entry here stops matching;
// the build should report entries whose id is not in the pool, and puzzles that need an entry
// and have none, so a changed program gets a fresh look rather than a stale sentence.
//
// Each value is inline Markdown (`code` spans), true of that program and its real output.
// Grouped by the page the program comes from, in pool order.

export const PLAY_EXPLANATIONS: Record<string, string> = {
  // /learn/rust-at-a-glance/
  'r1pil': 'An `if` body must be a block in braces, even for a single statement. Without `{`, the parser stops at `println`.',
  '6mft2b': '`s.len()` is shorthand for `String::len(&s)`: a method call passes the value as `self`. `::` reaches into a type or module (`i32::MAX`, `std::cmp::max`), and `.` works on a value.',

  // /learn/statements-expressions/
  'sjvj70': '`let` is a statement, not an expression, so it cannot be the value on the right of another `let`. Only `if` and `while` conditions accept a `let` inside them.',
  '1xwb9w6': '`continue` and `panic!` have the never type `!`, which fits where any type is expected. So an `if` can give `i` in one branch and `continue` in the other.',
  '1vbeufy': 'A block\'s value is its last expression. `{ double(4) }` is 8, but `double(4);` ends with a semicolon, so that block has no final expression and its value is `()`.',
  '58osi6': 'A braced `struct` declaration ends at its closing `}`. The `;` after it is not an item, so the file does not parse.',
  '6ymcjn': '`while let` loops as long as the pattern matches. `chars.next()` returns `Some(c)` for each character and then `None`, which ends the loop.',

  // /learn/declarations-types/
  'ozb8oo': 'Rust declares a variable as `let name: type`, not `type name`. The parser reads `i32` as an expression and then finds `count` where an operator or `;` should be.',
  'xw9eg5': 'In `300 as u8` the unsuffixed literal itself takes the type `u8`, and 300 does not fit in `0..=255`. The `overflowing_literals` lint is an error by default.',
  '71ui8r': 'A `char` always takes 4 bytes, but text in a `str` is UTF-8, where one character takes 1 to 4 bytes. `len` counts bytes, so `"é".len()` is 2.',
  '1z0wpaf': 'A `const` can be computed from other constants and used as an array length, since both are known at compile time. A `static` is one value at one address, so two references to `GREETING` point to the same place.',
  '6c3g7n': 'A `const` or `static` item always needs a written type; the compiler does not infer it for them, even from a literal.',
  'f1gz1p': 'This shows the usual declarations: `let` with an inferred type, `let mut` so `lives -= 1` is allowed, a written type on `ratio`, and a `const` and a `static`, which must state their types.',
  '1nbmmyn': 'Inference looks at the whole function: `push(1u8)` makes `bytes` a `Vec<u8>`, and adding `small` to get a `u64` makes `small` a `u64`. Literals with nothing deciding their type default to `i32` and `f64`.',
  'jcvry': '`type` is a keyword, so it cannot be a field name as it is. The raw identifier `r#type` is how to use a keyword as a name.',
  'p5gi92': 'A `let` without a value is fine as long as every path assigns it before it is read. Both branches of the `if` set `label` once, so it needs no `mut`.',
  'bff5un': '`let` works only inside a function body. At the top level of a file, a named value needs `const` or `static`.',
  'dg68x1': '`#![deny(nonstandard_style)]` turns the naming lints into errors: types must be `UpperCamelCase`, constants `UPPER_CASE`, and fields and variables `snake_case`. Each misnamed item is its own error.',
  '1bmken6': '`let` takes a pattern, not just a name, so it can unpack a tuple, a struct and an array. `_` matches a part without binding it.',
  've102w': 'Single quotes make a `char` literal, which holds exactly one character. Text of several characters needs double quotes: `"hello"`.',
  '7bth4d': 'A second `let spaces` makes a new variable, so it may have a new type (`usize` instead of `&str`). The `let x` inside the block shadows only until the block ends, so the outer `x` is still 1.',
  '13d26np': 'Nothing gives `1` another type, so it is an `i32`, and shifting a 32-bit value left by 40 overflows. The compiler sees this at build time, and `arithmetic_overflow` is an error by default.',
  '1tog0nd': 'All of these are valid string literals: a raw string `r"..."` keeps backslashes as they are, `r#"..."#` can hold quotes, a backslash at a line end skips the newline and indent, and an ordinary string may span lines.',
  'xlpj03': '`parse` and `collect` can produce many types, so they must be told which: with a turbofish `::<T>` on the call, or with a type on the variable. In `Vec<_>`, the compiler fills in the item type.',

  // /learn/what-rust-lacks/
  '1oo6pbb': 'Rust has no `++` operator. `count += 1` adds one.',
  '1bvc5ct': 'Rust\'s `match` has no fall-through, so `break` in an arm is not needed to end the arm: it leaves the enclosing `for` loop. `n` counts `i` = 0 and 1, then the loop stops at 2.',
  'lzhc76': 'Rust has no preprocessor, so `#define` means nothing to it. After `#` the parser expects an attribute, `#[...]` or `#![...]`.',
  '1g31ek1': 'Rust declares variables with `let`, not `auto`, and has no `new` or `delete`: a value is built by an ordinary function call and freed when its owner goes out of scope.',
  '4u8tcy': 'Rust function parameters cannot have default values, so `height: u32 = 1` is a syntax error. Every call passes every argument.',
  '7ro1x0': 'Rust runs `drop` automatically when a value goes out of scope, and locals are dropped in reverse order of declaration. So `b` is dropped before `a`, after the last line of `main`.',
  '1s71lg3': '`//` starts a comment, so `// 2;` hides the semicolon and the `let` statement never ends. Division is `/`.',
  '1s59g6d': '`//` starts a comment, so `a // b` is just `a`, and the function returns 7. Division is `/`.',
  'w09tib': 'An atomic can be changed through a shared reference, so a plain `static` (no `mut`, no `unsafe`) can hold a counter. `fetch_add` returns the old value, so `visit` adds 1 to report the new count.',
  'sr1n4o': 'Rust\'s `for` has one form, `for pattern in iterator`. There is no three-part `for`, no `for condition` loop (that is `while`), and no `:=` or `range`.',
  'ujmr0n': '`loop` is an expression: `break tries * 10` ends it and gives the loop that value. `continue` jumps back to the top until `tries` reaches 3.',
  't7119p': 'A method is written `pub fn bump(&mut self)`; `public` and `void` are not Rust. An `impl` block cannot hold a `static` item.',
  'm3ubdh': 'A label like `\'search` lets `break` leave the outer loop from inside the inner one. The search stops at the first 5, at row 1, column 1.',
  'g874gl': 'Rust has no decrement operator, so `--count` is `-(-count)`, which is 5, and `count` never changes. The `double_negations` lint that warns about this is turned off by the `allow`.',
  's9grt8': 'Each `let` statement must end with `;`, so the parser runs into the next line\'s `let` and `println`. The last line can go without one because it is the block\'s final expression.',
  'apogap': 'On integers `!` is bitwise NOT: it flips every bit. In two\'s complement `!5i32` is -6, and `!0u8` sets all eight bits, giving 255.',
  '1j7l49s': '`?` works on `Option` too: in a function that returns `Option`, `user?` returns `None` early when there is no user, and otherwise gives the `User`, whose `name` is then moved out.',
  '10ql259': 'Rust has no `class` keyword. Data goes in a `struct`, and methods go in an `impl` block.',
  'i1g0k6': 'Rust structs cannot inherit from other structs; there is no `extends`. Shared behaviour goes in traits, and shared data in a field that holds the other struct.',
  'sg5ywp': 'Rust has no C-style `for (init; cond; step)` loop and no `do ... while`. Counting is `for i in 0..3`, and a loop that runs at least once is a `loop` with a `break`.',
  '11om0x4': 'Rust has no `new` keyword. A struct is built with a literal, `Point { x: 1, y: 2 }`, or by a function such as a `Point::new` you write yourself.',
  'wjn9z9': 'Rust has no `++`, `--` or `? :` operators. The Rust forms are `count += 1`, `count -= 1`, and `if n % 2 == 0 { "even" } else { "odd" }`, since `if` is an expression.',
  '1anobac': '`?` on a `Result` either unwraps the `Ok` value or returns the `Err` from the function at once. `"x"` does not parse, so `double` returns that `ParseIntError` instead of panicking.',
  '1tto0kd': 'Rust has no `throw` and no `try`/`catch`. A function that can fail returns a `Result`, and the caller handles it with `match` or passes it on with `?`.',
  '1w0xv6t': 'Rust spells these `else if`, `&&` and `!`: there is no `elif`, `and` is not an operator, and bitwise NOT on a `u8` is `!a`, not `~a`.',
  '1ss2vb5': 'In edition 2024, taking a reference to a `static mut` is denied by the `static_mut_refs` lint, and `println!` takes a reference to `VISITS`. The `unsafe` block does not lift the lint.',
  'evbtkl': 'Rust has no `??`, `===` or `for ... of`. A default is `a.unwrap_or(5)`, equality is `==`, and a loop over a vector is `for x in v`.',

  // /learn/reading-signatures/
  '1649ku7': '`Option::map` runs the closure only on a `Some`, turning `Some("hello")` into `Some(5)`. On `None` it returns `None`; `None::<&str>` names the type, which a bare `None` would leave unknown.',
  '5vt9qf': '`entry(...).or_insert(0)` returns a `&mut u32` to the count, inserting 0 the first time a key is seen, and `*... += 1` adds to it in place. The mutable borrow of the map ends with that statement.',
  '1toe1m7': '`?` converts the `io::Error` into a `Box<dyn Error>` through `From`, so the function can return any error type. The file does not exist, and the `Err` arm prints the error instead of panicking.',
  '1hkep0h': 'A spawned thread may outlive `main`\'s locals, so its closure must own what it uses. `move` gives it `name`, and `join` returns the closure\'s result wrapped in `Ok`.',

  // /learn/macros-attributes-naming/
  '1vg8m29': 'Rust format strings use `{}` placeholders, not `%d`. With no `{}` in the string, the `count` argument is never used, and an unused argument is an error.',
  'rzvm0x': '`#[cfg]` keeps one of the two `os` functions and removes the other before compiling, so there is no duplicate definition. This run was on Linux, in a debug build.',
  '1gd0r4i': '`#[derive]` writes the `Debug`, `Clone` and `PartialEq` impls, so `{:?}`, `.clone()` and `==` all work. `{{` and `}}` print literal braces, and `{:#?}` pretty-prints over several lines.',
  '11o7qnj': 'There is no `d` or `f` format type. `{}` prints an integer as it is, and `{:.2}` prints a float with two decimals.',
  '1hyp65l': '`println!` needs a string literal first, with a `{}` for each argument. A placeholder can name a variable (`{count}`) but not a field (`{p.x}`), and the format string cannot be built with `+`.',

  // /learn/hello-world/
  '47arfj': '`println!` runs code, so it can only be used inside a function. At the top level of a file only items such as `fn`, `struct` and `const` are allowed.',

  // /learn/variables/
  '9usfsv': '`Cell` allows changing its contents through a shared reference (interior mutability), so `counter` needs no `mut`. `set` replaces the value and `get` copies it out.',
  'c57ykz': 'A `const fn` can run at compile time, so its result can initialize a `const`. `AREA` is computed during the build.',
  '1cgl1d': 'A `const` can be declared inside a function as well as at the top level. `days` becomes a `u32` because it is multiplied by the `u32` constant.',
  'hhfuqc': '`mut` belongs to the variable, not the value. The `String` moves from `first` into `second`, which is declared `mut`, so `second` can push to it.',
  '69hhge': '`r` holds a `&mut` reference, so it can change `v` through it without being `mut` itself; `mut` on `r` would only let it point elsewhere. The borrow ends after `r.push(2)`, so `v` can be printed.',
  '611stl': '`#![deny(unused)]` makes unused-code warnings errors. The `let total` inside the loop is a new variable that is never read, so the outer `total` is never changed and its `mut` is flagged too.',
  '1u3wz1y': '`let total` inside the loop makes a new variable that shadows the outer one, so each `total + n` is computed and thrown away. The outer `total` is never changed and stays 0.',
  '1cy7dgs': 'The second `let speed` is a new variable, so it can have a different type: `i32` (4 bytes) first, then `f64` (8 bytes). `{}` prints the `f64` value 144.0 as `144`.',
  'dbcr3d': '`a = 10` assigns to the one outer variable, so the change outlives the block. `let b = 10` makes a new variable that shadows the outer `b` only until the block ends.',
  '19a45a1': 'A `static` can live inside a function and keeps its value between calls. An atomic can be updated through a shared reference without `mut` or `unsafe`, and arguments are evaluated left to right, giving 1 2 3.',
  'j2r2uu': 'A name starting with `_` turns off the unused-variable warning, and `let _ = 6` binds nothing at all. `_kept` is still an ordinary variable and can be read.',
  'pyftm2': '`#![deny(unused)]` makes unused-code warnings errors: `scratch` is never read, and `total` is never changed, so its `mut` is unnecessary.',

  // /learn/types/
  '1q8qexy': '`as` between floats and integers never fails: a float is cut toward zero and clamped to the target range, NaN becomes 0, and an integer becomes the nearest float. 16777217 has no exact `f32`, so it rounds to 16777216.',
  '1vj28i3': 'Floats are not `Ord` because of NaN, so `sort_by` with `total_cmp` supplies an order. `total_cmp` puts this NaN after every number.',
  'rum7mb': 'In `300 as u8` the unsuffixed literal itself takes the type `u8`, and 300 does not fit in `0..=255`. The `overflowing_literals` lint is an error by default.',
  '1qkiwec': 'With nothing else to decide, an integer literal is an `i32`, and 3,000,000,000 is above the `i32` maximum of 2,147,483,647. An out-of-range literal is an error by default.',
  '1mcqvfb': '`255 + 1` is computed as a `u8` here, and the compiler can see at build time that it overflows. The `arithmetic_overflow` lint is an error by default.',
  '12hhc5x': 'None of these calls can panic: the `checked_`, `wrapping_`, `saturating_` and `overflowing_` methods say what happens on overflow (`None`, wrap around, clamp, or a flag). `i32::MIN` has no positive `i32` counterpart, so its `checked_abs` is `None`.',

  // /learn/if-else/
  'els0lp': '`if` is an expression, so it can be the value of a `let` or a function argument, as long as both branches give the same type. A branch that is a block gives its last expression, `doubled + 1`.',
  '12vp5pi': 'An `if`/`else if`/`else` chain is one expression, and here it is the function\'s return value; every branch is a `&\'static str`. The first true condition wins, so 10 is "large".',
  'y3jxss': 'Comparison operators cannot be chained in Rust. The range test is written `1 < x && x < 5`.',
  '54wojh': 'This shows scoping: the `n` bound by `if let` exists only in the first branch, and a bare block keeps `len` local to it.',
  '3d6p5y': 'Since edition 2024, `if let` can be chained with `&&` (a let chain), and the later condition can use `n`. `"-3"` parses but fails `n > 0`, so it takes the `else` branch.',
  '1cbtz81': '`let ... else` binds `n` for the rest of the function when the pattern matches. When it does not, the `else` block runs, and it must exit (return, break, continue or panic): here it returns 0.',
  '198rf1x': 'A `let` chain can join conditions only with `&&`. With `||`, the body could run without `n` having been bound.',
  'e8pwcb': 'These are ordinary comparisons and boolean operators. The last line works because `&` binds tighter than `==` in Rust, so `a & 1 == 1` is `(a & 1) == 1`.',
  'v3dbm6': '`&` binds tighter than `==` in Rust, so `x & 1 == 0` means `(x & 1) == 0`, a `bool`.',
  '763351': '`String` implements `PartialEq<&str>`, so a `String` and a `&str` can be compared with `==`. The comparison looks at the characters, not at where they are stored.',
  '1ocx6ip': '`then_some` turns a `bool` into an `Option`. Its argument is an ordinary function argument, so `costly()` runs even though the result is `None`.',

  // /learn/loops/
  'x85lu7': 'Rust has no `++` operator. `n += 1` adds one.',
  '4qvmbf': '`match` is not a loop, so `break` inside an arm leaves the enclosing `for`. The loop prints 1 and 2 and stops at 3.',
  '1g5a850': 'The loop never computes `len - 1` itself: `(0..len).rev()` counts down from the top and yields nothing for an empty slice, so the `usize` index never goes below zero.',
  '1qxolzc': 'A `for` loop calls `next()` until it gets `None`, which is what the `loop` does by hand. A range is a plain struct with `start` and `end` fields, and `2..5` excludes 5.',
  '15mvovb': 'A range of floats cannot be iterated, so the loop counts integers and scales each one with `i as f64`. `{}` prints 0.0 and 1.0 as `0` and `1`.',
  '12euhat': 'An array can be looped over by value, as `for s in scores` does. `enumerate` pairs each item with its index.',
  '1ve3fer': 'A labelled block can be left early with `break \'search value`; otherwise its value is its last expression, `"none"`. `for &x in xs` copies each `i32` out of its reference.',
  'rq6dav': 'Adapters apply in order. `(1..10).rev().step_by(3)` takes every third number counting down from 9, while `(1..10).step_by(3)` gives 1, 4, 7, and `.rev()` then walks those backwards.',
  '1mexy2m': '`for mut i` makes each pass\'s `i` a mutable local. Changing it to 3 affects only that pass; the range still yields 2 next, so the loop runs 5 times.',
  'l9ulav': '`0..=255u8` includes 255 and runs 256 times without overflowing the `u8`, while `0..255u8` stops before 255. The counters are `i32`, so 256 fits.',

  // /learn/match/
  '1p2qtte': '`m @ 1..=59` tests the range and binds the value to `m`, and the bare `m` arm catches everything else, so the match is exhaustive. 90000 s is 1500 minutes, or 25 h 0 min.',
  '1pp8y6o': 'Arms are tried top to bottom, so `\'a\'` matches the vowel arm before the letter range. `\'é\'` is in none of the ASCII ranges, so only `_` matches it.',
  'emxtrt': 'A `const` name in a pattern compares against the constant, where a `let` name would bind a new variable. `limit` is used in a guard, `if n > limit`, which is an ordinary comparison.',
  '55l98h': 'The ranges cover every `u8` from 0 to `u8::MAX`, so the compiler sees that the match is exhaustive without a `_` arm.',
  '1ezkgja': 'The compiler does not reason about what guards cover, so the final `_` is what makes this match exhaustive. Arms are tried in order, and 7 fails every guard and reaches `_`.',
  '9bl087': '`matches!` turns a pattern, with an optional `if` guard, into a `bool`. All four values fit their patterns, so each line prints `true`.',
  'o79pfj': 'A tuple of tuples can be matched as one value, and guards are tried in order. The first move keeps its first coordinate, so it is "same column"; the last changes both and reaches `_`.',
  '3prh1c': '`continue` has type `!`, so the `Err` arm can skip to the next item instead of giving an `i32`. Only 4 and 9 are added.',
  'j3ccjq': '`_` matches every remaining variant, so the `match` is exhaustive with only `Red` named. `Yellow` and `Green` both get "go".',
  '167used': 'A plain name in a pattern binds a new variable; it does not compare with the outer `limit`. So the `limit` arm matches every value, the `_` arm can never run, and the `deny` makes that an error.',
  '1vsa1rw': 'A plain name in a pattern binds whatever value is there; it does not compare with the outer `limit`. So the first arm matches every `n`, and the `allow` silences the warnings about it.',
  '1mhscbk': 'Slice patterns match by length: `[]`, `[only]` and `[a, b]` cover lengths 0 to 2, and `[first, .., last]` covers every slice of two or more, so the match is exhaustive.',
  '1h33zxo': 'Matching on the tuple `(n % 3, n % 5)` checks both remainders at once, and `(0, 0)` comes first, so 15 is FizzBuzz rather than Fizz.',
  'u92rv8': '`match` is an expression, so its value goes straight into `size`. The ranges plus `_` cover every `i32`.',

  // /learn/functions/
  '15n6jvy': 'A `const fn` can be called at compile time, so it can size an array type and initialize a `const` or `static`. It is also an ordinary function at run time.',
  'h18jhh': 'Every function parameter needs its own type. `fn add(a, b: i32)` leaves `a` without one; the fix is `a: i32, b: i32`.',
  'lpkntr': '`impl Trait` in a parameter accepts any type with that trait: a closure that captures `extra` is still an `Fn(i32) -> i32`, and both an integer and a `&str` implement `Display`.',
  '1lvc9fc': 'A closure can use local variables such as `rate`, which a nested `fn` cannot. It only borrows `rate` to read it, so `rate` can still be printed.',
  '1jrqr36': 'A function can be declared inside another function; `is_even` is visible only inside `describe`.',
  'r0pms8': 'Functions can be called before they appear in the file: the order of items does not matter.',
  't92fbo': '`a` is an `i32`, which is `Copy`, so `bump` gets its own copy and `a` stays 5. A `mut` parameter is a local the function may change, and `let qty` shadows the parameter.',
  'ge45vu': 'A plain program: each function states its parameter and return types, and `greet` returns nothing (`()`), so it has no `->`.',

  // /learn/tuples/
  '157yvel': 'Tuples compare slot by slot, left to right, and the first slot that differs decides; `&str` compares lexicographically. Tuples of ordered types are `Ord`, so `sort()` works on the array.',
  '1k6otb9': 'A tuple needs parentheses: `return (1, 2);`. Without them, the comma after `1` is not valid in a `return`.',
  '19f8pgz': 'A function returns several values as one tuple, which the caller can unpack with a pattern or read by position (`pair.0`). Integer `/` truncates, so 17 / 5 is 3 with remainder 2.',

  // /learn/stack-heap/
  '4xlvjv': '`let m = n` copies an `i32`, so both stay usable. `let b = a` moves the `String`: its pointer, length and capacity go to `b`, the heap text stays put, and `a` is not used again.',
  'yihwwl': '`Point` derives `Copy`, so `let mut b = a` copies it and `a` stays usable. Changing `b.x` changes only the copy; two `i32` fields make 8 bytes.',
  'j8v5d0': '`r` points at `x` itself. `Box::new(x)` copies the `i32` into a new heap allocation, so `b` points somewhere else; the reference and the box are both 8 bytes in this run.',

  // /learn/copy-or-reference/
  'cx1xoo': 'Without `move`, the closure borrows `shared` mutably, and the borrow ends after the last call, so `shared` can be printed. With `move`, the closure gets its own copy of the `i32` `owned`, so the outer `owned` stays 0.',
  '5xl26q': '`clone` makes a separate `Vec`, so changing `copy` leaves `scores` alone, and `let first = scores[0]` copies the `i32` out before `scores[0]` changes. The total is 99 + 20 + 30 = 149.',

  // /learn/ownership/
  '1vuy505': 'Cloning a `Vec` allocates a new buffer and clones each element, and a cloned `String` gets its own copy of the text. Pushing to `b` grew only `b`\'s buffer, so the capacities differ.',
  '6xgczk': '`let b = a` moves the `Vec`: its pointer, length and capacity are copied into `b`, and the heap buffer is not touched. `a_buffer` is a raw pointer taken before the move, and comparing it borrows nothing.',

  // /learn/borrowing/
  '1bjugsw': 'The borrow `r` ends at its last use in `println!`, so `name` can be moved afterwards (non-lexical lifetimes).',

  // /learn/mutable-borrows/
  '1ef6dtm': '`&mut n` lets `add_one` change `n` itself. `add_one_to_copy` takes an `i32` by value, a copy, so its change does not reach `n`.',
  '17sywfp': 'The mutable borrow `writer` ends after its last use, `writer.push(30)`, so `scores` can be read and pushed to directly afterwards.',
  '1thpylh': '`for p in &mut prices` lends each element in turn, and that borrow ends with the loop. `0..prices.len()` is computed once, so each `prices[i] *= 2` is a short borrow of its own.',
  '16olz19': '`mem::swap`, `mem::replace` and `mem::take` move values in and out through a `&mut`, always leaving a valid value behind; `take` leaves the type\'s default, an empty `Vec`.',
  '1g7lp8q': '`v.push(v.len())` is accepted thanks to two-phase borrows: the mutable borrow for `push` is reserved, the argument is evaluated with a shared read, and only then is the borrow used. `w[0]` likewise copies an `i32` out first.',
  'aqnua1': 'Any number of shared references can exist at once, and a shared reference is `Copy`, so `let c = a` leaves `a` usable. Reading `n` directly is also fine while they exist.',
  '1h5p0w8': 'Passing `r` to a function that takes `&mut i32` reborrows it (`&mut *r`) instead of moving it, so `r` is still usable afterwards. 0 + 1 + 1 + 10 = 12.',
  'oo2tmq': 'The borrow checker tracks struct fields separately, so `&mut s.wins` and `&mut s.losses` can exist together. Both borrows end before `s` is read.',

  // /learn/structs/
  'xyfisi': 'Deriving `PartialEq`, `Eq` and `Hash` lets `Point` go in a `HashSet`. Equal points hash the same, so the second insert of (1, 2) adds nothing.',
  '1mb4vuz': 'Tuple structs have unnamed fields read as `.0`, `.1`, and can be unpacked with a pattern. `Meters` is the size of its one `f64`, and a unit struct like `Marker` takes no space.',

  // /learn/option/
  '1cicm1m': '`get` returns `Option<&V>`, and here `V` is itself an `Option<u32>`. So a stored `None` comes back as `Some(None)`, while a missing key gives `None`.',
  '11tti4k': '`pop` returns `Some(item)` until the vector is empty, then `None`, which ends the `while let` loop. Calling `pop` again on the empty vector returns `None`; it does not panic.',

  // /learn/strings/
  '6v2rnf': '`&s[0..3]` is allowed because byte 3 is a character boundary: `h` is 1 byte and `é` is 2. The slice points into `s`\'s bytes, and a `&str` is a pointer plus a length.',
  '1hxpg3v': '`+` takes the left `String` by value and only borrows the right side, so `hello` is moved but `world` stays usable. `format!` borrows all its arguments, so `a`, `b` and `c` are untouched.',

  // /learn/vectors/
  'm695d3': 'The array has 3 elements and the index is the constant 5, so the compiler sees at build time that the access is out of bounds. The `unconditional_panic` lint turns that certain panic into an error.',
  'kkk787': 'An array is stored inline, so its size is its length times the item size, while a `Vec` is a fixed-size handle to heap memory. An array of `Copy` items is `Copy`, so `a` stays usable after `let b = a`.',
  'b9zt4t': 'The first push allocates a small capacity that depends on the element size: 8 for 1-byte items, 4 for items up to 1 KiB, and 1 for larger ones. This is the standard library\'s current rule, not a guarantee.',
  'ebnp4p': 'NaN is unordered: every comparison with it is false, even `nan == nan`, and `partial_cmp` returns `None`. `total_cmp` defines a full order, with -0.0 before 0.0 and this NaN last.',

  // /learn/maps/
  'x5k9sm': 'An `f64` cannot be a `HashMap` key, but its bits as a `u64` can. `f64::NAN` always has the same bits, so the second insert replaces the first, while 0.0 and -0.0 have different bits.',
  'pvhxfs': '`entry(...).or_default()` inserts an empty `Vec` the first time a length is seen and returns a `&mut` to it, so `push` adds to the right group. The keys are sorted before printing because a `HashMap` has no order.',
  'm44hb7': '`&str` keys borrow from `text`, which is fine because `text` outlives the map; `String` keys are owned copies. `get("red")` works on both, since a `String` key can be looked up with a `&str`.',
  'ctllog': 'Float `==` follows IEEE 754: NaN is not equal to anything, itself included, while ordinary values like 1.5 compare equal. That is why `f64` has `PartialEq` but not `Eq`.',
  'w3svvy': '`insert` returns `false` when the value is already in the set. A `BTreeSet` keeps its items sorted, so `intersection`, `union` and `difference` yield them in order.',
  '1lc13gh': '`entry(name).or_insert(0)` gives a mutable count to increment. The pairs are collected into a `Vec` and sorted, since a `HashMap` iterates in no particular order.',

  // /learn/patterns/
  '1ib2rlx': '`as_deref` turns `&Option<String>` into `Option<&str>`, so a string-literal pattern like `Some("ana")` can match it. Nothing moves out of `nick`.',
  '1lsurpi': 'Matching on `&nick` or `nick.as_ref()` binds `n` as a `&String`, so the `String` stays in `nick`. Matching on `&mut nick` gives a `&mut String` that can change it in place.',
  'dgooph': 'A pattern cannot carry a type annotation like `_n: i32`, and patterns do not test types. `value` is already an `i32`, so a plain `_n` arm would match it.',
  'n6ln3o': '`_` is not a binding, so `let _ = s` moves nothing and `s` is still usable. In `let (_, right) = pair`, only `pair.1` moves; `pair.0` can still be read.',
  '1b0j0uv': 'A slice pattern needs a slice, so the `Vec` is matched through `as_slice()` or `stack[..]`. `[.., top]` covers every non-empty slice, so with `[]` the match is exhaustive, and `only` and `top` copy `i32`s out.',

  // /learn/for-collections/
  '1la91a4': '`for item in &items` borrows the vector, so breaking out early leaves every item in it. The items are dropped only at the end of `main`, in order a, b, c.',
  '1v1jvhv': '`drain(..)` moves items out as it goes. Each item is dropped at the end of its pass, and when the loop breaks, dropping the `Drain` removes the unvisited `c` too, so the vector ends up empty.',
  'zf7wo5': 'Adapter order matters: `enumerate().rev()` numbers first and then reverses, so each index stays with its item, while `rev().enumerate()` reverses first and numbers from 0.',
  '1nlo038': '`for` over `&nums` yields `&i32`, over `&mut nums` yields `&mut i32`, and over `nums` yields `i32`, moving the `Vec` into the loop. That last loop is the last use of `nums`, so the move is fine.',
  '1btjtd1': 'Looping over `&nums` gives `&i32` items. `*x` and the pattern `&x` both copy the `i32` out, and `x + 1` works on the reference directly because `&i32 + i32` is implemented.',

  // /learn/closures/
  '1c8rupw': 'Since edition 2021 a closure captures only the fields it uses, so `show` borrows `p.name` alone, and `p.score` can change while `show` is alive.',
  'ah8yjn': 'A `&dyn Fn` or `Box<dyn Fn>` is a fat pointer, an address plus a vtable pointer: 16 bytes here. A plain `fn` pointer is one address, the same size as `&i32`.',
  '1q288xr': '`move || i` copies that pass\'s `i` into the closure, so each closure keeps its own value: 0, 1 and 2.',
  'wjznpy': '`move` moves the `&mut y` reference into the closure and copies `x`. The mutable borrow of `y` ends after the closure\'s last call, so `y` can be printed afterwards.',
  'ggl7a4': '`move` copies the `i32` `count` into the closure, so the closure changes its own copy. The outer `count` stays 0.',
  '1evmzht': '`move` gives the closure ownership of `name`, but the body only reads it, so the closure is `Fn` and can be called twice.',
  'vxlqgb': 'Closures that capture nothing coerce to plain `fn` pointers, so both `if` branches have the type `fn(i32) -> i32`. In the array, the two closures also coerce to one `fn` type.',
  '114i7wg': '`move || name` gives the `String` away when called, so it can run only once: it is `FnOnce`. `for job in jobs` takes each box by value, and a `Box<dyn FnOnce()>` can be called by value.',
  'oy203': '`&greet` is itself an `Fn()`, since `&F` implements `Fn` when `F` does, so `call_twice` borrows the closure rather than taking it. `greet` is still there for the last call.',
  'cbu9mj': 'A nested `fn` is an ordinary named item, visible inside its own body, so it can call itself recursively.',
  '1ocj8tw': '`move` copies `x` into the closure when the closure is created, so it keeps 1. Assigning `x = 2` afterwards changes only the outer variable.',
  '1uobp72': 'The key returned by `sort_by_key` cannot borrow from the element it is given, but `|p| &p.name` returns a reference into `p`. An owned key (`p.name.clone()`) or `sort_by` with a comparison avoids that.',
  '1e0jydq': '`thread::spawn` needs a closure that owns what it uses, and `move` gives it `name`. `join` waits for the thread to finish.',

  // /learn/iterators/
  '410398': 'Iterator adapters are lazy values: the chain is a nested struct, and nothing runs until `collect`. The closures capture nothing, so the whole chain is the slice iterator\'s 16 bytes.',
  '19hlkwh': '`iter()` yields references, so `first` is a `&String` pointing at the `String` inside the `Vec`, not a copy. `ptr::eq` compares the two addresses.',

  // /learn/traits/
  'o5xg0k': '`Display` and `Vec<i32>` both come from the standard library, so implementing one for the other directly is not allowed (the orphan rule). Wrapping the `Vec` in a local type, `Numbers`, makes the impl legal.',
  '1nugw16': 'A trait describes behaviour, not data: it can declare methods, associated types and constants, but not fields like `name: String`.',

  // /learn/generics/
  'xt90fl': '`T: Add` means two `T`s can be added, and `T::Output` names the result type. `&i32 + &i32` is implemented with output `i32`, so the reference case works too.',
  'wethfh': 'A trait method can have a default body. `char` implements `Describe` with an empty `impl` block, so it gets the default, while `i32` overrides it.',
  'mbx4vj': 'A const generic can appear in a type only as a bare `N`; an expression like `N + 1` in the return type is not allowed on stable Rust.',
  '1tngnp3': 'Generic parameters must be `Sized` by default, which would rule out `str`; `?Sized` lifts that, so `show` accepts `&str`. `size_of_val` then measures the 5 bytes of text and the 8-byte `i64`.',

  // /learn/common-traits/
  '1iyplad': 'The standard library has no derive for `Display`, only for traits such as `Debug`, `Clone` and `PartialEq`, so a `Display` impl is written by hand.',

  // /learn/returning-references/
  '1bbmsj4': 'The function writes into a `String` the caller owns instead of returning a new one. `clear` empties it but keeps its allocation, so all three greetings reuse the same buffer.',
  '1cfvulq': 'Returning a `String` moves it to the caller: the pointer, length and capacity are copied, and the heap text stays where it was. That is why the address matches.',
  '1sor0mg': 'With one `&mut` input, elision ties the returned `&mut i32` to `scores`. The caller adds 100 through it, and the borrow ends with that statement, before `scores` is printed.',
  '1q600pq': 'A `&\'static str` must point at data that lives for the whole run: an element of a `static` does, and so does a `String` given away with `Box::leak`, which is never freed.',
  'ca6vv7': 'A string literal is stored in the program\'s binary, so its type is `&\'static str` and a function can return it.',
  'no18bz': 'With two reference inputs the return lifetime must be named; `\'a` says the result borrows from both. Both arguments are string literals, which live for the whole run.',

  // /learn/lifetimes/
  'z9laij': 'With one `&mut` input, the returned `&String` borrows from `map`, and that borrow ends once `println!` has printed it. The second call can then borrow `map` mutably again.',
  'gag19y': 'The signature promises a result that lives for `\'a`, but `y` has lifetime `\'b`, and nothing says `\'b` lasts as long as `\'a`. Adding `\'b: \'a`, or using one lifetime for both, fixes it.',
  'w8kfg2': '`Excerpt<\'a>` holds a `&str` into `text`, which is fine because `text` outlives `excerpt`. The struct is just the 16-byte slice reference, and `part` points at the start of `text`\'s bytes.',
  '2pqr9g': '`longest` returns a reference that is valid while both inputs are. `first` and `second` live to the end of `main`, past the use of `result`.',
  '1xbk2dl': 'When a method takes `&self`, elision gives the returned `&str` the lifetime of `self`. Returning `other`, which has its own lifetime, breaks that promise.',
  'y4xa9x': '`T: \'static` means `T` holds no borrow that could end early, not that the value lives forever. An owned `String` and a `Noisy` holding a `&\'static str` qualify, and each is dropped when `consume` returns.',

  // /learn/modules/
  '1lybf08': 'Modules in one crate can refer to each other in any order, even in a cycle, since the crate is compiled as a whole. The two functions call each other until `n` reaches 0.',
  '14x6pts': 'An item declared in a module shadows a glob import of the same name, so `GREEN` is the local 99 and there is no conflict. `colors::GREEN` still reaches the other one.',
  '1whviis': '`price` is `pub`, but its return type `Cents` is private to `shop`. The `private_interfaces` lint reports that, and `#![deny(private_interfaces)]` makes it an error.',
  '5gjkfw': 'Two functions can share a name when they live in different modules; each is reached by its own path.',

  // /learn/smart-pointers/
  '1oqp239': '`Arc::clone` makes a second owner of the same `Vec`, and `move` gives it to the thread. After `join`, the thread\'s `Arc` has been dropped, so `main`\'s is the only owner left.',
  '15xuczc': '`Box` and `Rc` implement `Deref`, so method calls reach the `String` inside, and `&Box<String>` or `&Rc<String>` coerce to `&str` through two derefs. `&*shared` derefs by hand.',
  '186ygdu': 'Pointers to unsized types like `str`, `[i32]` or `dyn Debug` are fat: an address plus a length or vtable pointer, 16 bytes here, while `Box<i32>` is one 8-byte address. `Rc::clone` adds a second owner.',
  '1v51a1f': '`log.borrow().clone()` copies the lines, and the `Ref` is dropped at the end of that statement, so `borrow_mut` in the loop finds no other borrow. The loop walks the copy, so the push does not disturb it.',

  // /learn/borrow-checker/
  '17wwx9v': '`counter` returns a `&mut u32` borrowed from `map`, and each borrow ends at the end of its statement, so the second call can borrow `map` again. `or_default` starts a new count at 0.',

  // /learn/threads/
  '1t66hig': '`Builder` sets a thread\'s name and stack size, and its `spawn` returns a `Result` because the OS can refuse. The main thread is named "main", and a thread from plain `thread::spawn` has no name.',
  '12n1xg0': 'All threads are started before any is joined, and the handles are joined in the order they were created, so the results line up with the inputs whatever order the threads finish in.',
  'eqmqnc': '`available_parallelism` returns a `Result` holding a `NonZero<usize>`, so when it succeeds the count is at least 1.',
  '194vox0': '`thread::scope` joins every thread it spawned before it returns, so the threads may borrow `words`, and one may borrow `longest` mutably, without `move` or `Arc`.',
  'igzovs': 'The thread gets a clone moved into it, so `main` keeps the original `names` and can use it while the thread runs.',

  // /learn/send-sync/
  'xxal0s': '`Arc` lets the four threads share one `Mutex`, and `lock()` gives one thread at a time access to the count. All threads are joined before the total is read.',
  'rhkfhp': '`thread::spawn` needs what the closure takes to be `Send`. The `+ Send` in `Box<dyn Fn() -> i32 + Send>` promises that, so `job` can move to the new thread.',
  'r0nl19': 'Everything here runs on one thread, so a `Mutex<Rc<i32>>` is fine. Through the guard the code clones the `Rc` and swaps it out, so `copy` and `taken` are two owners of the first allocation.',
  '1kz01y2': 'Threads in a `thread::scope` may borrow locals, since the scope waits for them. The thread borrows `total` and locks the `Mutex` itself, so no `Arc` or `move` is needed.',
  '1a1gp5s': 'Scoped threads may borrow from outside the scope, because `thread::scope` joins them all before it returns. `hits` is an atomic, so every thread can add to it through a shared reference: 5 + 4 + 5 = 14.',
  'i2qctw': 'A `static` must be `Sync`, and an `AtomicU32` is, so every thread can update `HITS` without `unsafe`. The closures capture nothing, so they meet `spawn`\'s `\'static` requirement.',

  // /learn/files-io/
  '18t4bb0': '`BufReader` can read from a byte slice, and `lines()` returns each line whole, however long, without its newline.',
  '17yg4lg': '`flush` pushes out the prompt that `print!` left in the buffer. Standard input was empty in this run, so `read_line` returned 0 bytes, which means end of input, not an error.',
  '1usoyel': '`fs::write` creates the file or replaces its contents, and `read_to_string` and `read` return it as a `String` or as bytes. `?` passes any I/O error out of `main`, which returns `io::Result<()>`.',

  // /learn/text/
  '1rvide3': '`chars()` yields Unicode scalar values, not what a reader sees as letters. Reversing them puts the combining accent (U+0301) after the `l`, so the accent now sits on the `l`.',
  '1pfkrcf': '`sort` on strings compares bytes: uppercase ASCII comes before lowercase, `"file10"` before `"file2"`, and `é` (bytes 195, 169) after `z` (122). The lowercase key fixes only the case.',
  '1fcgcye': 'String `==` compares bytes. `é` as one char (U+00E9) is 2 bytes, but `e` plus a combining accent (U+0301) is two chars and 3 bytes, so the strings look alike yet differ.',

  // /learn/env-time-process/
  '1y0zv4y': 'In edition 2024, `env::set_var` and `env::remove_var` are `unsafe` functions, so they are called inside `unsafe` blocks. After the removal, `env::var` returns `Err(NotPresent)`.',

  // /learn/formatting/
  '1bv8hjx': '`write!` returns a `Result`, and the program prints it instead of unwrapping it. The 8-byte buffer filled up, so the write failed partway and kept the first 8 bytes.',
  '1bhf514': '`dbg!` prints the location, the expression and its value to stderr, then returns the value, so `dbg!(2 + 3) * 10` is 50. Passing references (`&name`, `&v`) keeps the values from being moved into the macro.',
  'jhacfd': '`{}` prints text as it is, while `{:?}` prints a quoted literal with escapes for tabs, quotes, newlines and invisible characters. `{:?}` on a float always shows it as a float, so `1.0` keeps its `.0`.',
  'j9d8fx': 'Width is applied by each type\'s own formatting code. The `Debug` of a `str` ignores it, and `Option`\'s derived `Debug` passes it to the value inside, giving `Some(    1)`. Formatting to a `String` first pads the whole thing.',
  '3515ex': '`format_args!` packages a format string and its arguments as `fmt::Arguments` without building a `String`, and `{args}` prints it. The `info!` macro passes its tokens through, so specs like `{:>6.2}` still work.',
  '1obg1m0': '`fmt::from_fn` turns a closure into a value that implements `Display`, so `row` can return `impl Display` without a new type. The `+ \'_` says that value borrows `self`.',
  '1fbubbq': '`{:.1?}` on an array passes the precision to each element\'s `Debug`, so 2.26 prints as 2.3. The `map` and `join` version formats each number with `{s:.1}` itself.',
  'dgl9va': 'Format specs can take width and precision from arguments: `width$` names a variable, `1$` an argument position, and `.*` uses the next argument as the precision. Those arguments must be `usize`.',
  'bn1xe0': '`{}` uses `Display`, written by hand here, and `{:?}` uses `Debug`, derived. A type can have both, and each placeholder picks one.',

  // /learn/reading-macros/
  'ylsgp9': 'The macro\'s rule expects `key => value`, and the call writes `key: value`. A `macro_rules!` call has to match a rule token by token, so the `:` matches nothing.',
  'n9m359': '`my_vec!` has a rule for no arguments and one for comma-separated expressions, and `0; 3` matches neither. The `[x; n]` form works with `vec!` only because `vec!` has a rule for it.',
  '1em72fa': 'An `expr` fragment in a macro rule may be followed only by `=>`, `,` or `;`, so a rule with `$key:expr :` is rejected when the macro is defined.',

  // /learn/unsafe/
  'g6phrr': '`as_bytes` returns a view of the same memory as the `&str`, so it needs no copy and no `unsafe`. `é` is two bytes in UTF-8 (195, 169).',
  '1kwlbyw': 'Making a raw pointer with `&raw const` is safe, and so is `is_null`, even after `x` is gone; only reading through the pointer needs `unsafe`, and this program never does.',
  'ddux0s': 'In edition 2024 an `extern` block must be written `unsafe extern "C"`, because the compiler cannot check that the declared signatures match the C side.',
  '1vqurtp': 'In an `unsafe extern` block, functions are unsafe to call unless marked `safe`, so `strlen` needs `unsafe` and `sqrt` does not. `strlen` counts bytes, and `é` is two, so both lengths are 6.',
  '1s2qdgq': '`#![forbid(unsafe_code)]` makes every `unsafe` block in the crate an error. Making the raw pointer with `&raw const` is safe; reading through it needs `unsafe`.',
  'a65m5i': 'Raw pointers can be copied and aliased freely; only dereferencing them needs `unsafe`. Both point at `n`, so it becomes 1 + 10 + 100 = 111.',
  '16e3xm0': '`Mutex::new` is a `const fn`, so a `Mutex` can initialize a `static`, and locking it gives mutable access without `static mut` or `unsafe`.',
  'jmxozn': 'A `Vec` is a pointer, a capacity and a length: three words. With capacity 4 and length 3, slot 3 exists in memory but holds no value, so `get(3)` returns `None`.',

  // /learn/idioms/
  '12otp16': 'A `&[u32]` parameter accepts any borrowed slice: `&[7, 8]` and `&[]` coerce from arrays, and `&vec![9]` derefs from `&Vec<u32>`. `first()` gives `None` for the empty slice, so `unwrap_or(0)` returns 0.',
  'hv0q9t': '`log.iter()` borrows the list only until `collect` finishes, so the new lines are built first and `extend` can then borrow it mutably. Reading and changing the `Vec` never overlap.',
  '1m4q2lu': '`parse` infers `u16` from the return type, and the function hands the `Result` to the caller. `"http"` fails to parse, and the caller picks a default instead of panicking.',

  // /checkpoints/abstractions/
  '15ewlge': 'A derived order compares enum variants by declaration order, and compares the data inside only when both values are the same variant. So `Mid(200) < High` is true.',
  'gbhxpg': 'The derived `PartialEq` and `PartialOrd` compare the `f64` inside, and NaN is neither equal to nor ordered with anything. So `missing == missing` is false and `partial_cmp` returns `None`.',
  '1kw7edy': '`biggest` returns a `&T` into the slice, so it needs no `Copy` or `Clone`: `*item > *best` only reads the values through the references. With one reference input, the result borrows from `items`.',
  'fz66tu': 'With a `Clone` bound, `biggest` can copy the winning `String` with `.clone()` and return it by value; it never moves anything out of the borrowed slice.',

  // /checkpoints/basics/
  'v8xj7p': 'Integer `/` truncates toward zero and `%` takes the sign of the left side, so -7 / 2 is -3 and -7 % 3 is -1, while `rem_euclid` gives 2. `0.1 + 0.2` is not exactly `0.3` in binary floating point.',
  'sxtuag': '`continue \'outer` starts the next `i`, and `break \'outer` ends both loops. The multiples of 3 at (1,3), (2,3) and (3,3) are counted without printing, and at (4,4) `i + j > 6` ends everything.',
  'ndl86k': 'A bare name in a pattern binds a new variable rather than comparing with the outer `target`, so the one arm matches every `n` and the `match` is exhaustive. The compiler only warns that both `target`s are unused.',
  '1l0sipt': '`0..n` excludes `n` and never computes `n - 1`, so for `n = 0` the range is empty and the sum is 0.',

  // /checkpoints/collections/
  'jy1d47': 'Iterator adapters are lazy: building the chain runs nothing, and each `next()` pulls items through `map` and `filter` until one passes. So "start" prints first, and `map` runs on 1 and 2 before `Some(4)`.',
  '15i75t3': '`by_ref` lets `take_while` borrow the iterator instead of consuming it, so `numbers` can be used again. `take_while` had to pull 3 to see it fail, and that item is gone.',
  '1auxetp': '`rev().enumerate()` reverses first and then numbers from 0, while `enumerate().rev()` numbers first, so each index stays with its original letter.',
  'y554m7': 'The loop only reads `items` and pushes to a separate `extra` vector, so no borrow of `items` is active when `extend` changes it after the loop.',
  '1xyi7iz': 'Looping over indexes keeps no borrow across passes: `0..items.len()` is computed once, and each `items[i]` and `push` is a short borrow of its own. The range stays `0..3`, so the new 20 is never visited.',

  // /checkpoints/concurrency/
  'hme6e9': '`try_recv` never waits. After the 1 is taken, `tx2` is still alive, so the empty channel reports `Empty`; once every sender is dropped it reports `Disconnected`.',
  '37z7qx': '`fetch_add` returns the old value, 5. `compare_exchange` writes only when the current value equals the expected one: it is 6, so the first call returns `Err(6)` and the second stores 10 and returns `Ok(6)`.',
  'y84poj': 'Each thread gets its own `Arc` clone of one `Mutex<Vec>` and pushes while holding the lock. Threads may finish in any order, so the list is cloned and sorted before printing.',

  // /checkpoints/data/
  'mfvj46': '`len()` counts bytes, and `ï` and `é` take two each, so 12 bytes and 10 chars; `find` returns byte offsets. `&word[1..4]` is allowed because bytes 1 and 4 are character boundaries.',
  '1p47atm': '`..a` supplies only the fields not listed, so only `name` moves out of `a`. `age` was given explicitly, so `a.age` was never moved and can still be read.',
  'oo0ml0': '`insert` returns the value it replaced: `None`, then `Some(4)`. `or_insert(10)` inserts only the first time, so fig becomes 11 and then 12, and a `BTreeMap` prints its keys in sorted order.',
  '1mpomb': '`scores[0]` copies the `i32` out, so `first` is not a reference into the vector, and `push` is allowed afterwards.',

  // /checkpoints/ownership/
  '12mlb2u': 'An `i32` and an array of `i32` are `Copy`, so `bump` gets copies and the caller\'s `x` and `arr` are unchanged. The `Vec` is passed as `&mut`, so its change is seen outside.',
  '1wyjqsw': '`add_item` takes a `&mut Vec<i32>`, and `main` passes `&mut items` from a `let mut` binding, so the function can push to the caller\'s vector.',
  '4w4skx': 'Indexing keeps no borrow alive across the loop. In `v.push(v[i] * 10)` the argument is computed, copying an `i32`, before `push` uses its mutable borrow (a two-phase borrow).',
  '16vgmby': 'Moving `pair.0` out moves only that field; `pair.1` is still owned by `pair` and can be read. Rust tracks moves per field.',

  // /checkpoints/smart-pointers/
  'jxzir4': '`Rc::clone` makes two strong owners and `downgrade` a weak one. After `drop(a)`, `b` keeps the `String` alive so `upgrade` succeeds; after `drop(b)` the value is freed and `upgrade` returns `None`.',
  '1h0f6i8': '`drop(first)` releases one of two owners, so nothing is dropped yet. At the end of `main`, locals drop in reverse order of declaration: `boxed`, then `extra` (the last owner of "first"), then `second`.',
  '14aoxpj': '`Rc::make_mut` clones the `Vec` when another `Rc` shares it, so `mine` gets its own copy and `theirs` is untouched; each then has one owner. The second call finds `mine` unshared and pushes in place.',

  // /checkpoints/std/
  'hn045j': '`split` keeps every empty piece, the one after the last comma included, while `split_terminator` drops that final empty piece. `lines` does not add an empty line after the last newline, and `split_whitespace` skips runs of spaces.',
  'qll2jq': 'A `BinaryHeap` pops its greatest item, and `Reverse` flips the order, so the smallest number, 1, comes out first. `into_sorted_vec` sorts ascending by `Reverse`, which puts the largest number first.',
  'hh48df': '`chars().take(2)` counts characters, not bytes, so it never cuts `é` in half. Collecting them into a `String` gives "hé".',

  // /checkpoints/syntax/
  '1h0o1xg': 'A block\'s value is its last expression, so the first block gives 11. The block for `z` ends with a `let` statement, so its value is `()`, which `{:?}` prints.',
  '9rb2j8': 'The `_i32` suffix makes 300 an `i32`, which it fits, so no lint fires, and `as u8` keeps the low 8 bits: 44. Casts never fail: -1 becomes 255, 3.99 becomes 3, -5.5 clamps to 0, and `b\'a\' + 2` is `b\'c\'`.',
  'm1qlkd': '`item > best` compares two `&T`s, which works because `PartialOrd` extends to references, and the result borrows from `items`, so no `Copy` or `Clone` is needed.',
  'tz51j': 'Each spec is valid: `>w$` takes its width from `w`, `^7.2` centres with 2 decimals, `#x` adds `0x`, and `05` pads with zeros after the sign. `{{` and `}}` print braces, and `{0}` reuses argument 0.',

  // /build/tracing/
  'rmj3x7': '`let _ =` does not bind, so the guard from `lock()` is dropped at once and the lock is not held. The `let_underscore_lock` lint makes this an error by default.',
}
