# Information Theory and Reliable Communication: Study companion

Original graduate-level study notes for Robert G. Gallager's *Information Theory and Reliable Communication* (John Wiley & Sons, 1968). The nine chapters follow the Wiley book, not the shorter CISM course of the same name. Section numbers match the print edition; the subtitles, worked cases, and review questions are original. The book and its exercise text are not included.

## Read

- Start with [the study map and labs](start.md) or browse [the Markdown chapters](chapters/).
- Run the searchable reader locally: `python3 -m http.server 8000 --bind 127.0.0.1`, then open `http://127.0.0.1:8000/`. The reader uses pinned CDN assets; Markdown and programs work independently of them.

## Run both labs

Requires Python 3.10+ and a Rust compiler supporting the 2021 edition. No packages needed.

```sh
python3 -m unittest discover -s tests -v
for name in capacity parity; do
  python3 "examples/$name.py"
  rustc --edition=2021 "examples/$name.rs" -o "/tmp/gallager-$name"
  "/tmp/gallager-$name"
  rustc --edition=2021 --test "examples/$name.rs" -o "/tmp/gallager-$name-test"
  "/tmp/gallager-$name-test"
done
```

The capacity lab compares its interval with analytic values on 79 channels; the extended Hamming lab checks all 592 cases with zero, one, or two flipped bits, and all 120 unordered pairs of codewords.

## Sources and license

- [Gallager's bibliography at MIT](https://web.mit.edu/gallager/www/pages/books.html) identifies the New York Wiley 1968 edition.
- [Publisher-supplied book metadata](https://books.google.com/books?id=Uc3uAAAAMAAJ) and [a later U.S. impression of the 1968 edition](https://pdfcoffee.com/information-theory-and-reliable-communication-gallager-pdf-free.html) identify the edition and contents (printed pp. xi–xiv). The impression is not represented as a physical first printing.
- The MIT license applies to the original companion only. It does not cover the textbook or linked sources.
