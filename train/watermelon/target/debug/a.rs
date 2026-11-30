pub use __cargo_equip::prelude::*;

use proconio::input;
fn main() {
    input! {
        n: i32,
    }
    if n % 2 == 0 {
        println!("YES");
    } else {
        println!("NO");
    }
}

// The following code was expanded by `cargo-equip`.

///  # Bundled libraries
///
///  - `registry+https://github.com/rust-lang/crates.io-index#proconio@0.6.0` licensed under `MIT OR Apache-2.0` as `crate::__cargo_equip::crates::proconio`
///
///  # License and Copyright Notices
///
///  - `registry+https://github.com/rust-lang/crates.io-index#proconio@0.6.0`
///
///      ```text
///      The MIT License
///      Copyright 2019 (C) statiolake <statiolake@gmail.com>
///
///      Permission is hereby granted, free of charge, to any person obtaining a copy of
///      this software and associated documentation files (the "Software"), to deal in
///      the Software without restriction, including without limitation the rights to
///      use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
///      the Software, and to permit persons to whom the Software is furnished to do so,
///      subject to the following conditions:
///
///      The above copyright notice and this permission notice shall be included in all
///      copies or substantial portions of the Software.
///
///      THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
///      IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
///      FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
///      COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
///      IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
///      CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
///
///      Copyright for original `input!` macro is held by Hideyuki Tanaka, 2019.  The
///      original macro is licensed under BSD 3-clause license.
///
///      Redistribution and use in source and binary forms, with or without
///      modification, are permitted provided that the following conditions are met:
///
///      1. Redistributions of source code must retain the above copyright notice, this
///         list of conditions and the following disclaimer.
///
///      2. Redistributions in binary form must reproduce the above copyright notice,
///         this list of conditions and the following disclaimer in the documentation
///         and/or other materials provided with the distribution.
///
///      3. Neither the name of the copyright holder nor the names of its contributors
///         may be used to endorse or promote products derived from this software
///         without specific prior written permission.
///
///      THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
///      ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
///      WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
///      DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
///      FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
///      DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
///      SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
///      CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
///      OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
///      OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
///      ```
#[allow(unused)]
mod __cargo_equip {
    pub(crate) mod crates {
        pub mod proconio {
            // Copyright 2019 statiolake <statiolake@gmail.com>
            //
            // Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
            // http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
            // http://opensource.org/licenses/MIT>, at your option. This file may not be copied, modified, or
            // distributed except according to those terms.

            #![allow(clippy::needless_doctest_main, clippy::print_literal)]

            //! Easy IO library for competitive programming.
            //!
            //! `proconio` provides an easy way to read values from stdin (or other source).  The main feature
            //! provided by this crate is `input!` macro (and its family, `read_value!`, `input_once!`,
            //! and `read_value_once!`).
            //!
            //! # Examples
            //!
            //! The macro's user interface is basically the same with [tanakh's input
            //! macro](https://qiita.com/tanakh/items/0ba42c7ca36cd29d0ac8).
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let source = AutoSource::from("32 54 -23");
            //!
            //! input! {
            //! #   from source,
            //!     n: u8,
            //!     m: u32,
            //!     l: i32,
            //! }
            //!
            //! // now you can use n, m and l as variable.
            //! println!("{} {} {}", n, m, l);
            //! # assert_eq!(n, 32);
            //! # assert_eq!(m, 54);
            //! # assert_eq!(l, -23);
            //! ```
            //!
            //! In above code, variables n, m and l are declared and stored values are read from stdin.
            //!
            //! You can declare mutable variables like below:
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let source = AutoSource::from("32 54");
            //!
            //! input! {
            //! #   from source,
            //!     n: u32,
            //!     mut m: u32,
            //! }
            //!
            //! m += n; // OK: m is mutable
            //! # assert_eq!(n, 32);
            //! # assert_eq!(m, 86);
            //! ```
            //!
            //! You can read an array or a matrix like this:
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let source = AutoSource::from("5 4 1 2 3 4 5 1 2 3 4 5 1 2 3 4 5 1 2 3 4 5");
            //!
            //! input! {
            //! #    from source,
            //!     n: usize,
            //!     m: usize,
            //!     a: [[i32; n]; m] // `a` is Vec<Vec<i32>>, (m, n)-matrix.
            //! }
            //! # assert_eq!(
            //! #     a,
            //! #     [
            //! #         [1, 2, 3, 4, 5],
            //! #         [1, 2, 3, 4, 5],
            //! #         [1, 2, 3, 4, 5],
            //! #         [1, 2, 3, 4, 5]
            //! #     ]
            //! # );
            //! ```
            //!
            //! If the first input is the length of the array, you can omit the length.  This is the only way
            //! to read jagged array (an array of arrays of which the member arrays can be of different sizes)
            //! at once.  (Of course you can use `input!` multiple times in for-loop to read such an array
            //! since `input!` can be used multiple times.)
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let source = AutoSource::from("3 3 1 2 3 0 2 1 2");
            //!
            //! input! {
            //! #   from source,
            //!     n: usize,
            //!     a: [[i32]; n],
            //! }
            //!
            //! // if you enter "3  3 1 2 3  0  2 1 2" to the stdin, the result is as follows.
            //! assert_eq!(
            //!     a,
            //!     vec![
            //!         vec![1, 2, 3],
            //!         vec![],
            //!         vec![1, 2],
            //!     ]
            //! );
            //! ```
            //!
            //! Strings can be read as `Vec<u8>` or `Vec<char>`.  Use `Bytes` and `Chars` to do so:
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! use proconio::marker::{Bytes, Chars};
            //! # let source = AutoSource::from("  string   chars\nbytes");
            //!
            //! input! {
            //! #     from source,
            //!     string: String, // read as String
            //!     chars: Chars,   // read as Vec<char>
            //!     bytes: Bytes,   // read as Vec<u8>
            //! }
            //!
            //! // if you enter "string chars bytes" to the stdin, they are like this.
            //! assert_eq!(string, "string");
            //! assert_eq!(chars, ['c', 'h', 'a', 'r', 's']);
            //! assert_eq!(bytes, b"bytes");
            //! ```
            //!
            //! You can read tuples:
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let source = AutoSource::from("1 2 3 4 5");
            //!
            //! input! {
            //! #   from source,
            //!     t: (i32, i32, i32, i32, i32),
            //! }
            //!
            //! // if you enter "1 2 3 4 5" to the stdin, `t` is like this.
            //! assert_eq!(t, (1, 2, 3, 4, 5));
            //! ```
            //!
            //! And you can freely combine these types.
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let source = AutoSource::from("4 3 1 1 1 1 2 2 2 2 3 3 3 3 4 4 4 4 5 5 5 5");
            //!
            //! input! {
            //! #   from source,
            //!     n: usize,
            //!     m: usize,
            //!     t: [([u32; m], i32); n],
            //! }
            //! # assert_eq!(
            //! #     t,
            //! #     [
            //! #         (vec![1,1,1],1),
            //! #         (vec![2,2,2],2),
            //! #         (vec![3,3,3],3),
            //! #         (vec![4,4,4],4),
            //! #     ]
            //! # );
            //! ```
            //!
            //! You can use `input!` macro multiple times.  For the second time, `input!` macro reads rest of
            //! input.  It works even if the first input stops at the middle of a line.  The subsequent reads
            //! will be started at the rest of the line.  This may be helpful for problems where multiple
            //! datasets are given once.
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! # let mut source = AutoSource::from("4 2 1 2 2 3 4 2 1 2 2 3 4");
            //!
            //! input! {
            //! #   from &mut source,
            //!     n: usize,
            //! }
            //!
            //! for i in 0..n {
            //!     input! {
            //! #       from &mut source,
            //!         m: usize,
            //!         a: [i32; m],
            //!     }
            //! #   assert_eq!(a[0], if i % 2 == 0 { 1 } else { 3 });
            //! #   assert_eq!(a[1], if i % 2 == 0 { 2 } else { 4 });
            //! }
            //! ```
            //!
            //! In addition to `Chars` and `Bytes`, `Usize1` and `Isize1` are also special types.  They are
            //! read as `usize` and `isize` respectively, but the read value is decremented.  It enables us to
            //! automatically convert 1-indexed vertices numbers to 0-indexed array indices.
            //!
            //! ```
            //! # extern crate proconio;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::input;
            //! use proconio::marker::Usize1;
            //! # let mut source = AutoSource::from("4   1 3   3 4   6 1   5 3");
            //!
            //! input! {
            //! #   from &mut source,
            //!     n: usize,
            //!     edges: [(Usize1, Usize1); n],
            //! }
            //!
            //! // if you enter "4   1 3   3 4   6 1   5 3", the decremented value is stored.
            //! assert_eq!(edges[0], (0, 2));
            //! assert_eq!(edges[1], (2, 3));
            //! assert_eq!(edges[2], (5, 0));
            //! assert_eq!(edges[3], (4, 2));
            //! ```
            //!
            //! `Usize1` and `Isize1` doesn't hold actual value, so you cannot have value of the type.  Thus,
            //! they are only useful inside `input!` or `#[derive_readable]`.  You can think the reason these
            //! types exist is to tell "how to read the value".  This how-to can be defined through `Readable`
            //! trait.  This trait doesn't require the output type to be the same with the implementor.
            //! `Usize1` is implementing `Readable` trait, and there the type of read value is defined as
            //! `usize`.  You can implement `Readable` for your own type to read values in customized way.
            //!
            //! Finally, you can make your own types `Readable` using `#[derive_readable]` attribute.  Types
            //! used in the struct are automatically translated to their output types, so a member declared as
            //! `Usize1` has type `usize` as real struct.
            //!
            //! **Note:** Using `#[derive_readable]` requires `derive` feature enabled.  To do so, open your
            //! Cargo.toml and modify the line of proconio from:
            //!
            //! ```toml
            //! proconio = "=(version)"
            //! ```
            //!
            //! to:
            //!
            //! ```toml
            //! proconio = { version = "=(version)", features = ["derive"] }
            //! ```
            //!
            //! Example of `#[derive_readable]`:
            //!
            //! ```
            //! # #[cfg(feature = "derive")]
            //! # {
            //! # extern crate proconio;
            //! use proconio::input;
            //! # use proconio::source::auto::AutoSource;
            //! use proconio::derive_readable;
            //!
            //! // Unit struct can derive readable.  This generates a no-op for the reading.  Not ignoring
            //! // the read value, but simply skip reading process.  You cannot use it to discard the input.
            //! #[derive_readable]
            //! #[derive(PartialEq, Debug)]
            //! struct Weight;
            //!
            //! #[derive_readable]
            //! #[derive(PartialEq, Debug)]
            //! struct Cost(i32);
            //!
            //! #[derive_readable]
            //! #[derive(Debug)]
            //! struct Edge {
            //!     from: usize,
            //!     to: proconio::marker::Usize1, // The real Edge::to has type usize.
            //!     weight: Weight,
            //!     cost: Cost,
            //! }
            //!
            //! fn main() {
            //! #   let source = AutoSource::from("12 32 35");
            //!     input! {
            //! #       from source,
            //!         edge: Edge,
            //!     }
            //!
            //!     // if you enter "12 32 35" to the stdin, the values are as follows.
            //!     assert_eq!(edge.from, 12);
            //!     assert_eq!(edge.to, 31);
            //!     assert_eq!(edge.weight, Weight);
            //!     assert_eq!(edge.cost, Cost(35));
            //! }
            //! # }
            //! ```
            //!
            //! # `read_value!` macro
            //!
            //! `read_value!` macro is a macro used inside the `input!` macro, but using it directly is also
            //! useful in some cases. Typically when you don't need to store the value into a variable.
            //!
            //! ```rust
            //! # extern crate proconio;
            //! use proconio::source::auto::AutoSource;
            //! use proconio::read_value;
            //! let mut source = AutoSource::from("2 3 4");
            //! let mut sum = 0;
            //! for _ in 0..read_value!(from &mut source, usize) {
            //!     sum += read_value!(from &mut source, u32);
            //! }
            //! assert_eq!(sum, 7);
            //! ```
            //!
            //! # Line-by-line input by default
            //!
            //! As of 0.6.0, `input!` and `read_value!` always read stdin line by line.  This is a
            //! deliberate change.  Previously, debug builds read line by line but release builds read
            //! everything at once.  That mismatch between local testing and the judge occasionally
            //! caused trouble, most notably with interactive problems.  Meanwhile, input speed is
            //! rarely the bottleneck in Rust, so this change should not cause TLEs in practice.
            //!
            //! The old line-by-line macros, `input_interactive!` and `read_value_interactive!`, are
            //! still available but now deprecated, since `input!` and `read_value!` do the same job.
            //!
            //! If you still want the fastest possible I/O for non-interactive problems, use
            //! `input_once!` and `read_value_once!` instead.  They read the entire input at once,
            //! which is slightly faster than reading line by line.  They do not work with interactive
            //! problems, and cannot be mixed with the line-by-line macros in one program.
            //!
            //! The usage of those macros is the same as the normal ones.  Refer to the documentation of
            //! [input!](input) and [read_value!](read_value) for further information.
            //!
            //! # `#[fastout]`
            //!
            //! If you import `proconio::fastout`, you can use `#[fastout]` attribute.  Adding this attribute
            //! to your `main()`, your `print!` and `println!` become faster.
            //!
            //! **Note:** Using `#[proconio::fastout]` requires `derive` feature enabled.  To do so, open your
            //! Cargo.toml and modify the line of proconio from:
            //!
            //! ```toml
            //! proconio = "=(version)"
            //! ```
            //!
            //! to:
            //!
            //! ```toml
            //! proconio = { version = "=(version)", features = ["derive"] }
            //! ```
            //!
            //! Example of `#[fastout]`:
            //!
            //! ```
            //! # #[cfg(feature = "derive")]
            //! # {
            //! # extern crate proconio;
            //! use proconio::fastout;
            //!
            //! #[fastout]
            //! fn main() {
            //!     print!("{}{}, ", 'h', "ello"); // "hello"       (no newline)
            //!     println!("{}!", "world");      // "world!\n"
            //!     println!("{}", 123456789);     // "123456789\n"
            //! }
            //! # }
            //! ```
            //!
            //! ## Closures having `print!` or `println!` in `#[fastout]` function
            //!
            //! You cannot create a closure containing `print!` or `println!` in `#[fastout]` function.  This
            //! is because the closure becomes thread-unsafe since the closure refers the unlocked stdout
            //! introduced by `#[fastout]` attribute.  If this were not prohibited, an invalid usage of such a
            //! closure would produce a very complex error messages.  For example, `std::thread::spawn()`,
            //! which requires its argument closure to be thread-safe, causes a confusing error.
            //!
            //! Yes, it is too conservative to make all of such closures compilation error because it is
            //! actually no problem to use such a closure only inside a single thread.  This is related to a
            //! limitation in `#[fastout]` implementation.
            //!
            //! For more technical details, see documentation for `#[fastout]` in `proconio-derive`.
            //!
            //! ### How to resolve this error
            //!
            //! Consider you want to run this code:
            //!
            //! ```compile_fail
            //! use proconio::fastout;
            //!
            //! #[fastout]
            //! fn main() {
            //!     let thread = std::thread::spawn(|| {
            //!         let x = 3;
            //!         let y = x * x;
            //!         println!("{}", y);
            //!     });
            //!
            //!     thread.join().unwrap();
            //! }
            //! ```
            //!
            //! You will get an error like below.
            //!
            //! ```text
            //! error: Closures in a #[fastout] function cannot contain `print!` or `println!` macro
            //!
            //! note: If you want to run your entire logic in a thread having extended size of stack, you can
            //! define a new function instead.  See documentation (https://.....) for more details.
            //!
            //! note: This is because if you use this closure with `std::thread::spawn()` or any other
            //! functions requiring `Send` for an argument closure, the compiler emits an error about thread
            //! unsafety for our internal implementations.  If you are using the closure just in a single
            //! thread, it's actually no problem, but we cannot check the trait bounds at the macro-expansion
            //! time.  So for now, all closures having `print!` or `println!` is prohibited regardless of the
            //! `Send` requirements.
            //!  --> src/test.rs:10:9
            //!    |
            //! 10 |         println!("{}", y);
            //!    |         ^^^^^^^
            //! ```
            //!
            //! If your `print!` is relying on the calculation in the thread, you can instead return the result
            //! from the thread.
            //!
            //! ```
            //! # #[cfg(feature = "derive")]
            //! # {
            //! use proconio::fastout;
            //!
            //! #[fastout]
            //! fn main() {
            //!     let thread = std::thread::spawn(|| {
            //!         let x = 3;
            //!         x * x
            //!     });
            //!
            //!     let y = thread.join().unwrap();
            //! #   assert_eq!(y, 9);
            //!     println!("{}", y);
            //! }
            //! # }
            //! ```
            //!
            //! If you are doing so complex job that it's too difficult to returning the results from your
            //! closure...
            //!
            //! ```compile_fail
            //! use proconio::fastout;
            //!
            //! # fn some_function(_: String) -> impl Iterator<Item = String> { vec!["hello".to_string(), "world".to_string()].into_iter() }
            //! # fn some_proc(x: &str) -> &str { x }
            //!
            //! #[fastout]
            //! fn main() {
            //!     let context = "some context".to_string();
            //!     let thread = std::thread::spawn(move || {
            //!         // Use many println! and the order is very important
            //!         // It's possible to aggregate the result and print it later, but it's not easy to read
            //!         // and seems ugly.
            //!         println!("this is header.");
            //!         for (i, item) in some_function(context).enumerate() {
            //!             print!("Item #{}: ", i);
            //!             print!("{}", some_proc(&item));
            //!             println!("({})", item);
            //!         }
            //!     });
            //!
            //!     thread.join().unwrap();
            //! }
            //! ```
            //!
            //! ...you can use a function instead.
            //!
            //! ```
            //! # #[cfg(feature = "derive")]
            //! # {
            //! use proconio::fastout;
            //!
            //! # fn some_function(_: String) -> impl Iterator<Item = String> { vec!["hello".to_string(), "world".to_string()].into_iter() }
            //! # fn some_proc(x: &str) -> &str { x }
            //!
            //! // You can add #[fastout] here
            //! #[fastout]
            //! fn process(context: String) {
            //!     // It's completely OK since this #[fastout] is a thing inside `process()`
            //!     println!("this is header.");
            //!     for (i, item) in some_function(context).enumerate() {
            //!         print!("Item #{}: ", i);
            //!         print!("{}", some_proc(&item));
            //!         println!("({})", item);
            //!     }
            //! }
            //!
            //! // You must not add #[fastout] here!  It causes deadlock.
            //! // #[fastout]
            //! fn main() {
            //!     let context = "some context".to_string();
            //!     let thread = std::thread::spawn(move || process(context));
            //!     thread.join().unwrap();
            //! }
            //! # }
            //! ```
            //!
            //! **Important Note:** If you *spawn a new thread* which runs another function annotated with
            //! `#[fastout]`, you must not add `#[fastout]` to the caller.  If you add `#[fastout]` in caller
            //! too, then the caller has the lock for the stdout, and so callee cannot acquire the lock forever
            //! --- deadlock.  This is not the case when the caller and callee is executed in the same thread,
            //! since the lock of stdout is reentrant.  We cannot warn about this kind of deadlock since we
            //! don't know annotations attached to the function to be called.  (In the above example, we can't
            //! know whether the function `process()` has `#[fastout]` attribute or not.)
            //!
            //! If your code is so complex that you cannot avoid deadlock, you should give up using
            //! `#[fastout]` and simply use `println!` or manually handle your stdout in usual Rust way.
            //!
            //! ## Issues of printing order
            //!
            //! `#[fastout]` enables buffering to stdout, so if you print something in other functions between
            //! two prints in main, the order of printing may differ.  In other words, the below example
            //!
            //! ```
            //! # #[cfg(feature = "derive")]
            //! # {
            //! # use proconio::fastout;
            //! fn foo() { println!("between"); }
            //! #[fastout]
            //! fn main() {
            //!     println!("hello");
            //!     foo();
            //!     println!("world");
            //! }
            //! # }
            //! ```
            //!
            //! *likely* prints like
            //!
            //! ```text
            //! between
            //! hello
            //! world
            //! ```
            //!
            //! If you don't like this behavior, you can remove `#[fastout]` from your `main()`.
            //!

            pub use crate::__cargo_equip::macros::proconio::*;

            pub mod marker {
                // Copyright 2019 statiolake <statiolake@gmail.com>
                //
                // Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
                // http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
                // http://opensource.org/licenses/MIT>, at your option. This file may not be copied, modified, or
                // distributed except according to those terms.

                //! Declares special marker types.

                use crate::__cargo_equip::crates::proconio::source::{Readable, Source};
                use std::io::BufRead;

                /// Chars: read a string as array of chars.
                pub enum Chars {}

                impl Readable for Chars {
                    type Output = Vec<char>;
                    fn read<R: BufRead, S: Source<R>>(source: &mut S) -> Vec<char> {
                        source.next_token_unwrap().chars().collect()
                    }
                }

                /// Bytes: read a string as array of bytes.
                pub enum Bytes {}

                impl Readable for Bytes {
                    type Output = Vec<u8>;
                    fn read<R: BufRead, S: Source<R>>(source: &mut S) -> Vec<u8> {
                        source.next_token_unwrap().bytes().collect()
                    }
                }

                /// Usize1: 1-indexed usize.  Output of reading has type usize.
                pub enum Usize1 {}

                impl Readable for Usize1 {
                    type Output = usize;
                    fn read<R: BufRead, S: Source<R>>(source: &mut S) -> usize {
                        // panic if the subtraction overflows
                        usize::read(source)
                            .checked_sub(1)
                            .expect("attempted to read the value 0 as a Usize1")
                    }
                }

                /// Isize1: 1-indexed isize.  Output of reading has type isize.
                pub enum Isize1 {}

                impl Readable for Isize1 {
                    type Output = isize;
                    fn read<R: BufRead, S: Source<R>>(source: &mut S) -> isize {
                        // FIXME: Which is appropriate, forbidding all negative values or only isize::MIN. For now
                        // we disallow only isize::MIN.
                        // ensure the value is more than isize::MIN, or subtract overflows.
                        isize::read(source).checked_sub(1).unwrap_or_else(|| {
                            panic!(
                                concat!(
                                    "attempted to read the value {} as a Isize1:",
                                    " the value is isize::MIN and cannot be decremented"
                                ),
                                isize::MIN,
                            )
                        })
                    }
                }
            }
            pub mod source {
                // Copyright 2019 statiolake <statiolake@gmail.com>
                //
                // Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
                // http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
                // http://opensource.org/licenses/MIT>, at your option. This file may not be copied, modified, or
                // distributed except according to those terms.

                //! Defines whitespace-splitted token stream wrapping actual stream like stdin.
                //!
                //! The main is trait `Source`.  This is implemented to the following two type of source:
                //!
                //! 1. Read entire source at once.  (`once::OnceSource`)
                //! 1. Read source line by line.  (`line::LineSource`)
                //!
                //! `OnceSource` is very fast, while `LineSource` is handy for local debugging and interactive
                //! problems. `OnceSource` must read entire input before any other work and you must put EOF
                //! (Ctrl-D on Unix or Ctrl-Z on Windows) after input.  LineSource reads source one by one.
                //! Simply press enter to input.
                //!
                //! There is another source named `auto::AutoSource`.  `AutoSource` is `OnceSource` in release
                //! build, is `LineSource` in debug build.  This source is kept for backward compatibility, but
                //! it is no longer used by the macros: `input!` always uses `LineSource` and `input_once!`
                //! always uses `OnceSource`, regardless of the build profile, so that the behavior does not
                //! differ between local testing and the judge server.
                //!
                //! You can specify the source to be used in `input!` as follows:
                //!
                //! ```
                //! # extern crate proconio;
                //! use proconio::source::auto::AutoSource;
                //! use proconio::input;
                //!
                //! let source = AutoSource::from("32 54 -23");
                //! input! {
                //!     from source,
                //!     n: u8,
                //!     m: u32,
                //!     l: i32,
                //! }
                //!
                //! println!("{} {} {}", n, m, l);
                //! assert_eq!(n, 32);
                //! assert_eq!(m, 54);
                //! assert_eq!(l, -23);
                //! ```
                //!
                //! In above example, `OnceSource<BufReader<&[u8]>>` and `LineSource<BufReader<&[u8]>>` implements
                //! `From<&str>`, so you can create the source from a string literal.  You can create an instance
                //! directly from the value of type implementing `BufRead` by using `OnceSource::new()` and
                //! `LineSource::new()`.
                //!
                //! If you use `input!` macro with no source specified then it uses `LineSource` with stdin, and
                //! `input_once!` uses `OnceSource` with stdin.  `OnceSource` and `LineSource` behaves samely in
                //! point of the read result, but, unintentionally, it may differ in a bare possibility. If it
                //! should differ, you can manually specify the source of `input!`.
                use std::any::type_name;
                use std::fmt::Debug;
                use std::io::BufRead;
                use std::str::FromStr;

                pub mod line {
                    // Copyright 2019 statiolake <statiolake@gmail.com>
                    //
                    // Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
                    // http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
                    // http://opensource.org/licenses/MIT>, at your option. This file may not be copied, modified, or
                    // distributed except according to those terms.

                    use super::Source;
                    use crate::__cargo_equip::crates::proconio::source::tokens::Tokens;
                    use std::io::BufRead;

                    /// Source reading stream line by line.
                    ///
                    /// It is a wrapper for `BufRead`.  You can create `LineSource` from any type implementing
                    /// `BufRead`.
                    pub struct LineSource<R: BufRead> {
                        tokens: Tokens,
                        reader: R,
                    }

                    impl<R: BufRead> LineSource<R> {
                        /// Creates a `LineSource` by specified `BufRead`.
                        pub fn new(reader: R) -> LineSource<R> {
                            // dummy values.
                            LineSource {
                                tokens: "".to_owned().into(),
                                reader,
                            }
                        }

                        fn prepare(&mut self) {
                            while self.tokens.is_empty() {
                                let mut line = String::new();
                                let num_bytes = self
                                    .reader
                                    .read_line(&mut line)
                                    .expect("failed to get linel maybe an IO error.");

                                if num_bytes == 0 {
                                    // reached EOF
                                    return;
                                }

                                self.tokens = line.into();
                            }
                        }
                    }

                    impl<R: BufRead> Source<R> for LineSource<R> {
                        /// Gets a next token.
                        fn next_token(&mut self) -> Option<&str> {
                            // while tokens are empty, reads a new line.
                            self.prepare();
                            self.tokens.next_token()
                        }

                        /// Check if tokens are empty
                        fn is_empty(&mut self) -> bool {
                            self.prepare();
                            self.tokens.is_empty()
                        }
                    }

                    use std::io::BufReader;

                    /// You can create `LineSource` from `&str`.  Since `&[u8]` is a `Read`, `BufRead` can be easily
                    /// created by wrapping using `BufReader`.
                    impl<'a> From<&'a str> for LineSource<BufReader<&'a [u8]>> {
                        fn from(s: &'a str) -> LineSource<BufReader<&'a [u8]>> {
                            LineSource::new(BufReader::new(s.as_bytes()))
                        }
                    }
                }
                pub mod once {
                    // Copyright 2019 statiolake <statiolake@gmail.com>
                    //
                    // Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
                    // http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
                    // http://opensource.org/licenses/MIT>, at your option. This file may not be copied, modified, or
                    // distributed except according to those terms.

                    use super::Source;
                    use crate::__cargo_equip::crates::proconio::source::tokens::Tokens;
                    use std::io::BufRead;
                    use std::marker::PhantomData;

                    /// Source reading entire content for the first time.
                    ///
                    /// It is a wrapper for `BufRead`.  You can create `OnceSource` from any type implementing
                    /// `BufRead`.
                    pub struct OnceSource<R: BufRead> {
                        tokens: Tokens,

                        // to consume `R`.  Actually `OnceSource` is not need to have `R`, since reading is done in its
                        // constructor.  This is for the consistency with `LineSource` (To use smoothly through `AutoSource`).
                        _read: PhantomData<R>,
                    }

                    impl<R: BufRead> OnceSource<R> {
                        /// Creates `Source` using specified reader of `BufRead`.
                        pub fn new(mut source: R) -> OnceSource<R> {
                            let mut context = String::new();
                            source
                                .read_to_string(&mut context)
                                .expect("failed to read from source; maybe an IO error.");

                            OnceSource {
                                tokens: context.into(),
                                _read: PhantomData,
                            }
                        }
                    }

                    impl<R: BufRead> Source<R> for OnceSource<R> {
                        /// Gets a next token.
                        fn next_token(&mut self) -> Option<&str> {
                            self.tokens.next_token()
                        }

                        /// Check if tokens are empty
                        fn is_empty(&mut self) -> bool {
                            self.tokens.is_empty()
                        }
                    }

                    use std::io::BufReader;

                    /// You can create `OnceSource` from `&str`.  Since `&[u8]` is a `Read`, `BufRead` can be easily
                    /// created by wrapping using `BufReader`.
                    impl<'a> From<&'a str> for OnceSource<BufReader<&'a [u8]>> {
                        fn from(s: &'a str) -> OnceSource<BufReader<&'a [u8]>> {
                            OnceSource::new(BufReader::new(s.as_bytes()))
                        }
                    }
                }
                mod tokens {
                    use std::{iter::Peekable, ptr::NonNull, str::SplitWhitespace};

                    pub(super) struct Tokens {
                        // iterator that refers to `current_context`
                        tokens: Peekable<SplitWhitespace<'static>>,

                        // context `tokens` reffering to
                        _current_context: CurrentContext,
                    }

                    impl Tokens {
                        pub(super) fn next_token(&mut self) -> Option<&str> {
                            self.tokens.next()
                        }

                        pub(super) fn is_empty(&mut self) -> bool {
                            self.tokens.peek().is_none()
                        }
                    }

                    impl From<String> for Tokens {
                        fn from(current_context: String) -> Self {
                            let current_context = CurrentContext::from(current_context);

                            // # Safety
                            //
                            // - `tokens` is dropped before `current_context`.
                            // - `current_context` is not accessed directly until dropped.
                            unsafe {
                                let tokens =
                                    current_context.0.as_ref().split_whitespace().peekable();
                                Self {
                                    tokens,
                                    _current_context: current_context,
                                }
                            }
                        }
                    }

                    // # Safety
                    //
                    // - `current_context` is not accessed directly until dropped.
                    // - `Box<str>: Send`.
                    unsafe impl Send for Tokens {}

                    // # Safety
                    //
                    // - `current_context` is not accessed directly until dropped.
                    // - `Box<str>: Sync`.
                    unsafe impl Sync for Tokens {}

                    struct CurrentContext(NonNull<str>);

                    impl From<String> for CurrentContext {
                        fn from(s: String) -> Self {
                            // deallocating the extra capacity
                            let s = s.into_boxed_str();

                            Self(NonNull::new(Box::leak(s)).unwrap())
                        }
                    }

                    impl Drop for CurrentContext {
                        fn drop(&mut self) {
                            // # Safety
                            //
                            // The pointee should be no longer refferred.
                            unsafe { drop(Box::from_raw(self.0.as_mut())) };
                        }
                    }
                }

                pub mod auto {
                    //! Defines `AutoSource`.
                    //!
                    //! It is `LineSource` for debug build, `OnceSource` for release build.

                    #[cfg(debug_assertions)]
                    pub use super::line::LineSource as AutoSource;
                    #[cfg(not(debug_assertions))]
                    pub use super::once::OnceSource as AutoSource;
                }

                /// The main trait. Types implementing this trait can be used for source of `input!` macro.
                pub trait Source<R: BufRead> {
                    /// Gets a whitespace-splitted next token.
                    fn next_token(&mut self) -> Option<&str>;

                    /// Check if tokens are empty
                    #[allow(clippy::wrong_self_convention)]
                    fn is_empty(&mut self) -> bool;

                    /// Force gets a whitespace-splitted next token.
                    fn next_token_unwrap(&mut self) -> &str {
                        self.next_token().expect(concat!(
                            "failed to get the next token; ",
                            "maybe reader reached an end of input. ",
                            "ensure that arguments for `input!` macro is correctly ",
                            "specified to match the problem input."
                        ))
                    }
                }

                // &mut S where S: Source is also source.
                impl<R: BufRead, S: Source<R>> Source<R> for &'_ mut S {
                    fn next_token(&mut self) -> Option<&str> {
                        (*self).next_token()
                    }

                    fn is_empty(&mut self) -> bool {
                        (*self).is_empty()
                    }
                }

                /// A trait representing which type can be read from `Source`.
                ///
                /// If you want to read your own type using `input!`, you can implement this trait for your type.
                /// Alternatively, you can add `#[derive_readable]` if you put `use
                /// proconio_derive::derive_readable` in your source.  It automatically implements `Readable` if
                /// all members of your type are `Readable`.
                pub trait Readable {
                    type Output;
                    fn read<R: BufRead, S: Source<R>>(source: &mut S) -> Self::Output;
                }

                // implementations of Readable for any `FromStr` types including primitives.
                impl<T: FromStr> Readable for T
                where
                    T::Err: Debug,
                {
                    type Output = T;
                    fn read<R: BufRead, S: Source<R>>(source: &mut S) -> T {
                        let token = source.next_token_unwrap();
                        match token.parse() {
                            Ok(v) => v,
                            Err(e) => panic!(
                                concat!(
                                    "failed to parse the input `{input}` ",
                                    "to the value of type `{ty}`: {err:?}; ",
                                    "ensure that the input format is collectly specified ",
                                    "and that the input value must handle specified type.",
                                ),
                                input = token,
                                ty = type_name::<T>(),
                                err = e,
                            ),
                        }
                    }
                }

                /// A trait that specifies how to read a value of some type from `Source` in such a way that is only
                /// known at runtime, such as reading a vector or graph whose size is specified at runtime.
                ///
                /// ```
                /// # use proconio::source::RuntimeReadable;
                /// # use proconio::source::auto::AutoSource;
                /// # use proconio::source::Source;
                /// # use proconio::input;
                /// # use proconio::marker::Usize1;
                /// # use std::io::BufRead;
                /// struct DirectedGraph(usize, usize);
                /// impl RuntimeReadable for DirectedGraph {
                ///     type Output = Vec<Vec<usize>>;
                ///
                ///     fn read<R: BufRead, S: Source<R>>(self, source: &mut S) -> Self::Output {
                ///         let DirectedGraph(n, m) = self;
                ///
                ///         input! {
                ///             from source,
                ///             edges: [(Usize1, Usize1); m],
                ///         };
                ///
                ///         let mut g = vec![vec![]; n];
                ///         for e in edges {
                ///             g[e.0].push(e.1);
                ///         }
                ///         g
                ///     }
                /// }
                ///
                /// # let mut source = AutoSource::from("2 3\n1 1\n1 2\n2 2\n");
                /// input! {
                /// #   from source,
                ///     n: usize,
                ///     m: usize,
                ///     g: with DirectedGraph(n, m),
                /// }
                /// ```
                pub trait RuntimeReadable {
                    type Output;
                    fn read<R: BufRead, S: Source<R>>(self, source: &mut S) -> Self::Output;
                }
            }

            use crate::__cargo_equip::crates::proconio::source::{
                line::LineSource, once::OnceSource,
            };
            use std::sync::OnceLock;
            use std::{
                io::{self, BufRead},
                sync::Mutex,
            };
            use std::{
                io::{BufReader, Stdin},
                sync::MutexGuard,
            };

            // Prepares a short path to `Readable` to enables rust-analyzer to infer `Readable::Output`.
            #[doc(hidden)]
            pub use crate::__cargo_equip::crates::proconio::source::Readable as __Readable;

            pub enum StdinSource<R: BufRead> {
                Line(LineSource<R>), // for input!, read_value! and is_stdin_empty()
                Once(OnceSource<R>), // for input_once! and read_value_once!
            }

            impl<R: BufRead> source::Source<R> for StdinSource<R> {
                fn next_token(&mut self) -> Option<&str> {
                    match self {
                        StdinSource::Line(source) => source.next_token(),
                        StdinSource::Once(source) => source.next_token(),
                    }
                }

                fn is_empty(&mut self) -> bool {
                    match self {
                        StdinSource::Line(source) => source.is_empty(),
                        StdinSource::Once(source) => source.is_empty(),
                    }
                }
            }

            #[doc(hidden)]
            pub static STDIN_SOURCE: OnceLock<Mutex<StdinSource<BufReader<Stdin>>>> =
                OnceLock::new();

            /// Read input and define variable from specified source.
            ///
            /// Basic syntax is:
            ///
            /// ```text
            /// input! {
            ///     from source,          // optional: if you omitted, stdin is used by default.
            ///     (mut) variable: type, // mut is optional: mut makes the variable mutable.
            ///     (mut) variable: with runtime_readable, // RuntimeReadable version.
            ///     ...
            /// }
            /// ```
            ///
            /// The trailing comma is optional.  `source` can be anything implementing `Source`.  This macro
            /// moves out the specified source.  If you want to prevent moving, you can use `&mut source` since
            /// `&mut S` where `S: Source` also implements `Source`.
            #[macro_export]
            macro_rules! /*input*/__cargo_equip_macro_def_proconio_input {
                // terminator
                (@from [$source:expr] @rest) => {};

                // parse mutability
                (@from [$source:expr] @rest mut $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [$source]
                        @mut [mut]
                        @rest $($rest)*
                    }
                };
                (@from [$source:expr] @rest $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [$source]
                        @mut []
                        @rest $($rest)*
                    }
                };

                // parse variable pattern
                (@from [$source:expr] @mut [$($mut:tt)?] @rest $var:tt: $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [$source]
                        @mut [$($mut)*]
                        @var $var
                        @kind []
                        @rest $($rest)*
                    }
                };

                // parse `with` (the marker of RuntimeReadable type)
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [] @rest with $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [$source]
                        @mut [$($mut)*]
                        @var $var
                        @dyn_kind []
                        @rest $($rest)*
                    }
                };

                // parse kind (Readable type)
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [$($kind:tt)*] @rest) => {
                    let $($mut)* $var = $crate::__cargo_equip::crates::proconio::read_value!(@source [$source] @kind [$($kind)*]);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [$($kind:tt)*] @rest, $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @kind [$($kind)*] @rest);
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @rest $($rest)*);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [] @rest [$($tt:tt)*] $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @kind [[$($tt)*]] @rest $($rest)*);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [] @rest ($($tt:tt)*) $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @kind [($($tt)*)] @rest $($rest)*);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [] @rest $ty:ty, $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @kind [$ty] @rest, $($rest)*);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @kind [] @rest $ty:ty) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @kind [$ty] @rest);
                };

                // parse runtime kind (RuntimeReadable type)
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @dyn_kind [$($dyn_kind:tt)*] @rest) => {
                    let $($mut)* $var = $crate::__cargo_equip::crates::proconio::read_value!(@source [$source] @dyn_kind [$($dyn_kind)*]);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @dyn_kind [$($dyn_kind:tt)*] @rest, $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @dyn_kind [$($dyn_kind)*] @rest);
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @rest $($rest)*);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @dyn_kind [$($dyn_kind:tt)*] @rest $dyn_readable:expr) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @dyn_kind [$($dyn_kind)* $dyn_readable] @rest);
                };
                (@from [$source:expr] @mut [$($mut:tt)?] @var $var:tt @dyn_kind [$($dyn_kind:tt)*] @rest $dyn_readable:expr, $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input!(@from [$source] @mut [$($mut)*] @var $var @dyn_kind [$($dyn_kind)* $dyn_readable] @rest , $($rest)*);
                };
                (@from $($tt:tt)*) => {
                    compile_error!(concat!(
                        "Reached unreachable statement while parsing macro input.  ",
                        "This is a bug in `proconio`.  ",
                        "Please report this issue from ",
                        "<https://github.com/statiolake/proconio-rs/issues>."
                    ));
                };

                // interface
                (from $source:expr, $($rest:tt)*) => {
                    #[allow(unused_variables, unused_mut)]
                    let mut s = $source;
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [&mut s]
                        @rest $($rest)*
                    }
                };
                ($($rest:tt)*) => {
                    let mut locked_stdin = $crate::__cargo_equip::crates::proconio::__acquire_global_stdin_lock_line();
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [&mut *locked_stdin]
                        @rest $($rest)*
                    }
                    drop(locked_stdin); // release the lock
                };
            }
            macro_rules!input{($($tt:tt)*)=>(crate::__cargo_equip_macro_def_proconio_input!{$($tt)*})}

            /// Deprecated alias of input! macro.
            ///
            /// The input! macro now always reads the input line by line and works for interactive problems
            /// out of the box, so this macro is no longer needed. It is kept as an alias of input! for
            /// backward compatibility. Read the document of [input!](input) for further information.
            #[deprecated(
                since = "0.6.0",
                note = "`input!` now always reads the input line by line and works for interactive problems; use `input!` instead"
            )]
            #[macro_export]
            macro_rules! /*input_interactive*/__cargo_equip_macro_def_proconio_input_interactive {
                ($($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::input! {
                        $($rest)*
                    }
                };
            }
            macro_rules!input_interactive{($($tt:tt)*)=>(crate::__cargo_equip_macro_def_proconio_input_interactive!{$($tt)*})}

            /// Faster version of input! macro, reading the entire input at once.
            ///
            /// This macro reads the entire input at the first invocation and gives out tokens from the
            /// buffered input afterwards, which is slightly faster than the line-by-line reading of input!
            /// macro. Note the following restrictions:
            ///
            /// - It does not work with interactive problems: the first invocation blocks until the input
            ///   reaches EOF. For the same reason, when you feed the input by hand in a terminal, you need to
            ///   terminate the input by EOF (Ctrl-D on Unix or Ctrl-Z on Windows).
            /// - It cannot be mixed with the line-by-line macros (input!, read_value! or is_stdin_empty())
            ///   in one program. Such a mixed use causes a panic at run time.
            /// - It does not support the `from source` syntax. Use input! if you want to read from your own
            ///   source.
            ///
            /// Other than that, usage are the same with input! macro. Read the document of [input!](input)
            /// for further information.
            #[macro_export]
            macro_rules! /*input_once*/__cargo_equip_macro_def_proconio_input_once {
                (from $($rest:tt)*) => {
                    compile_error!(concat!(
                        "`input_once!` does not support the `from source` syntax.  ",
                        "Use `input!` with your own source instead."
                    ));
                };
                ($($rest:tt)*) => {
                    let mut locked_stdin = $crate::__cargo_equip::crates::proconio::__acquire_global_stdin_lock_once();
                    $crate::__cargo_equip::crates::proconio::input! {
                        @from [&mut *locked_stdin]
                        @rest $($rest)*
                    }
                    drop(locked_stdin); // release the lock
                };
            }
            macro_rules!input_once{($($tt:tt)*)=>(crate::__cargo_equip_macro_def_proconio_input_once!{$($tt)*})}

            /// Read input from specified source.
            /// Basic syntax is:
            ///
            /// ```text
            /// let variable = read_value!(type);
            /// let variable = read_value!(with runtime_readable);
            /// // or
            /// let variable = read_value!(from source, type);
            /// let variable = read_value!(from source, with runtime_readable);
            /// ```
            ///
            /// You can use any types that can be used with input! macro.
            #[macro_export]
            macro_rules! /*read_value*/__cargo_equip_macro_def_proconio_read_value {
                // array and variable length array
                (@source [$source:expr] @kind [[$($kind:tt)*]]) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@array @source [$source] @kind [] @rest $($kind)*)
                };
                (@array @source [$source:expr] @kind [$($kind:tt)*] @rest) => {{
                    let len = <usize as $crate::__cargo_equip::crates::proconio::__Readable>::read($source);
                    $crate::__cargo_equip::crates::proconio::read_value!(@source [$source] @kind [[$($kind)*; len]])
                }};
                (@array @source [$source:expr] @kind [$($kind:tt)*] @rest ; $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@array @source [$source] @kind [$($kind)*] @len [$($rest)*])
                };
                (@array @source [$source:expr] @kind [$($kind:tt)*] @rest $tt:tt $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@array @source [$source] @kind [$($kind)* $tt] @rest $($rest)*)
                };
                (@array @source [$source:expr] @kind [$($kind:tt)*] @len [$($len:tt)*]) => {{
                    let len = $($len)*;
                    (0..len)
                        .map(|_| $crate::__cargo_equip::crates::proconio::read_value!(@source [$source] @kind [$($kind)*]))
                        .collect::<Vec<_>>()
                }};

                // tuple
                (@source [$source:expr] @kind [($($kinds:tt)*)]) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@tuple @source [$source] @kinds [] @current [] @rest $($kinds)*)
                };
                (@tuple @source [$source:expr] @kinds [$([$($kind:tt)*])*] @current [] @rest) => {
                    (
                        $($crate::__cargo_equip::crates::proconio::read_value!(@source [$source] @kind [$($kind)*]),)*
                    )
                };
                (@tuple @source [$source:expr] @kinds [$($kinds:tt)*] @current [$($curr:tt)*] @rest) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@tuple @source [$source] @kinds [$($kinds)* [$($curr)*]] @current [] @rest)
                };
                (@tuple @source [$source:expr] @kinds [$($kinds:tt)*] @current [$($curr:tt)*] @rest, $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@tuple @source [$source] @kinds [$($kinds)* [$($curr)*]] @current [] @rest $($rest)*)
                };
                (@tuple @source [$source:expr] @kinds [$($kinds:tt)*] @current [$($curr:tt)*] @rest $tt:tt $($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::read_value!(@tuple @source [$source] @kinds [$($kinds)*] @current [$($curr)* $tt] @rest $($rest)*)
                };

                // normal other
                (@source [$source:expr] @kind [$kind:ty]) => {
                    <$kind as $crate::__cargo_equip::crates::proconio::__Readable>::read($source)
                };

                // runtime readable
                (@source [$source:expr] @dyn_kind [$dyn_kind:expr]) => {
                    $crate::__cargo_equip::crates::proconio::source::RuntimeReadable::read($dyn_kind, $source)
                };

                // unreachable
                (@source [$source:expr] @kind []) => {
                    compile_error!(concat!(
                        "Reached unreachable statement while parsing macro input.  ",
                        "This is a bug in `proconio`.  ",
                        "Please report this issue from ",
                        "<https://github.com/statiolake/proconio-rs/issues>."
                    ));
                };

                // interface
                (from $source:expr, with $($rest:tt)*) => {{
                    #[allow(unused_variables, unused_mut)]
                    let mut s = $source;
                    $crate::__cargo_equip::crates::proconio::read_value!(@source [&mut s] @dyn_kind [$($rest)*])
                }};
                (from $source:expr, $($rest:tt)*) => {{
                    #[allow(unused_variables, unused_mut)]
                    let mut s = $source;
                    $crate::__cargo_equip::crates::proconio::read_value!(@source [&mut s] @kind [$($rest)*])
                }};
                ($($rest:tt)*) => {{
                    let mut locked_stdin = $crate::__cargo_equip::crates::proconio::__acquire_global_stdin_lock_line();
                    let __res = $crate::__cargo_equip::crates::proconio::read_value!(from &mut *locked_stdin, $($rest)*);
                    drop(locked_stdin); // release the lock
                    __res
                }};
            }
            macro_rules!read_value{($($tt:tt)*)=>(crate::__cargo_equip_macro_def_proconio_read_value!{$($tt)*})}

            /// Deprecated alias of `read_value!` macro.
            ///
            /// The read_value! macro now always reads the input line by line and works for interactive
            /// problems out of the box, so this macro is no longer needed. It is kept as an alias of
            /// read_value! for backward compatibility. Read the document of [read_value!](read_value) for
            /// further information.
            #[deprecated(
                since = "0.6.0",
                note = "`read_value!` now always reads the input line by line and works for interactive problems; use `read_value!` instead"
            )]
            #[macro_export]
            macro_rules! /*read_value_interactive*/__cargo_equip_macro_def_proconio_read_value_interactive {
                ($($rest:tt)*) => {
                    $crate::__cargo_equip::crates::proconio::read_value!($($rest)*)
                };
            }
            macro_rules!read_value_interactive{($($tt:tt)*)=>(crate::__cargo_equip_macro_def_proconio_read_value_interactive!{$($tt)*})}

            /// Faster version of `read_value!` macro, reading the entire input at once.
            ///
            /// The restrictions of [input_once!](input_once) apply to this macro as well: it does not work
            /// with interactive problems, cannot be mixed with the line-by-line macros in one program, and
            /// does not support the `from source` syntax. Other than that, usage are the same with
            /// read_value! macro. Read the document of [read_value!](read_value) for further information.
            #[macro_export]
            macro_rules! /*read_value_once*/__cargo_equip_macro_def_proconio_read_value_once {
                (from $($rest:tt)*) => {
                    compile_error!(concat!(
                        "`read_value_once!` does not support the `from source` syntax.  ",
                        "Use `read_value!` with your own source instead."
                    ));
                };
                ($($rest:tt)*) => {{
                    let mut locked_stdin = $crate::__cargo_equip::crates::proconio::__acquire_global_stdin_lock_once();
                    let __res = $crate::__cargo_equip::crates::proconio::read_value!(from &mut *locked_stdin, $($rest)*);
                    drop(locked_stdin); // release the lock
                    __res
                }};
            }
            macro_rules!read_value_once{($($tt:tt)*)=>(crate::__cargo_equip_macro_def_proconio_read_value_once!{$($tt)*})}

            // Acquires the global stdin lock, initializing the source as the line-by-line reader if it is not
            // initialized yet. This must be public because it appears in macro-expanded code, but hidden in
            // doc because this implementation detail should be considered as private.
            #[doc(hidden)]
            pub fn __acquire_global_stdin_lock_line(
            ) -> MutexGuard<'static, StdinSource<BufReader<Stdin>>> {
                let locked_stdin = lock_global_stdin_source(|| {
                    StdinSource::Line(LineSource::new(BufReader::new(io::stdin())))
                });
                if let StdinSource::Once(_) = &*locked_stdin {
                    panic!(concat!(
                        "cannot use `input!` / `read_value!` (or their deprecated `_interactive` aliases) ",
                        "or `is_stdin_empty()` after `input_once!` / `read_value_once!`: the stdin source ",
                        "is already initialized to read the entire input at once.  ",
                        "Please use only one family of the macros in a program."
                    ));
                }
                locked_stdin
            }

            // Acquires the global stdin lock, initializing the source as the read-at-once reader if it is not
            // initialized yet. This must be public because it appears in macro-expanded code, but hidden in
            // doc because this implementation detail should be considered as private.
            #[doc(hidden)]
            pub fn __acquire_global_stdin_lock_once(
            ) -> MutexGuard<'static, StdinSource<BufReader<Stdin>>> {
                let locked_stdin = lock_global_stdin_source(|| {
                    StdinSource::Once(OnceSource::new(BufReader::new(io::stdin())))
                });
                if let StdinSource::Line(_) = &*locked_stdin {
                    panic!(concat!(
                        "cannot use `input_once!` / `read_value_once!` after `input!` / `read_value!` ",
                        "(or their deprecated `_interactive` aliases) or `is_stdin_empty()`: the stdin ",
                        "source is already initialized to read the input line by line.  ",
                        "Please use only one family of the macros in a program."
                    ));
                }
                locked_stdin
            }

            fn lock_global_stdin_source(
                init: impl FnOnce() -> StdinSource<BufReader<Stdin>>,
            ) -> MutexGuard<'static, StdinSource<BufReader<Stdin>>> {
                STDIN_SOURCE
                    .get_or_init(|| Mutex::new(init()))
                    .lock()
                    .expect(concat!(
                        "failed to lock the stdin; please re-run this program.  ",
                        "If this issue repeatedly occur, this is a bug in `proconio`.  ",
                        "Please report this issue from ",
                        "<https://github.com/statiolake/proconio-rs/issues>."
                    ))
            }

            /// Checks if some of tokens are left on stdin.
            ///
            /// This is useful when the number of test cases is not specified like ICPC problems.
            ///
            /// ```text
            /// loop {
            ///     if is_stdin_empty() {
            ///         break;
            ///     }
            ///
            ///     // do the normal logic
            ///     input! { ... }
            /// }
            /// ```
            pub fn is_stdin_empty() -> bool {
                use source::Source;
                // Note: this works with whichever source is in use, but if this is the first access to
                // stdin, it initializes the source as the line-by-line reader. In other words, calling this
                // function first and then using `input_once!` / `read_value_once!` is not allowed.
                let mut lock = lock_global_stdin_source(|| {
                    StdinSource::Line(LineSource::new(BufReader::new(io::stdin())))
                });
                lock.is_empty()
            }
        }
    }

    pub(crate) mod macros {
        pub mod proconio {
            pub use crate::{
                __cargo_equip_macro_def_proconio_input as input,
                __cargo_equip_macro_def_proconio_input_interactive as input_interactive,
                __cargo_equip_macro_def_proconio_input_once as input_once,
                __cargo_equip_macro_def_proconio_read_value as read_value,
                __cargo_equip_macro_def_proconio_read_value_interactive as read_value_interactive,
                __cargo_equip_macro_def_proconio_read_value_once as read_value_once,
            };
        }
    }

    pub(crate) mod prelude {
        pub use crate::__cargo_equip::crates::*;
    }

    mod preludes {
        pub mod proconio {}
    }
}
