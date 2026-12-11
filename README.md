# Queueing Systems, Volume I: Theory — study guide

An independent companion to Leonard Kleinrock’s **1975 Theory volume** (Wiley, ISBN 9780471491101), not the 1976 computer applications volume. The [Wiley edition record](https://www.wiley.com/en-us/Queueing%2BSystems%2C%2BVolume%2B1%3A%2BTheory%2C%2B1st%2BEdition-p-9780471491101) and [scanned print contents](https://external.dandelon.com/download/attachments/dandelon/ids/DE00457BC2DBCE2BCCBC1C12579960031B7DD.pdf#page=2) establish the edition and section order. Notes, worked examples, self-checks and figures are original. The [license](LICENSE) does not apply to the textbook.

- Read [Start here](start.md) or the [chapter index](CHAPTERS.md).
- Serve the searchable reader locally with `python3 -m http.server 8000`, then visit [localhost:8000](http://localhost:8000/). The reader uses pinned CDN dependencies. The Markdown and examples can be used without them. GitHub Pages is not enabled by this guide.
- Run the paired examples with Python 3.10+ and a stable Rust compiler (edition 2021), without external packages:

```sh
python3 -m unittest discover -s tests -v
out=$(mktemp -d)
for lab in mm1k lindley; do
  python3 "examples/python/$lab.py" || exit 1
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "$out/$lab-test" &&
    "$out/$lab-test" || exit 1
  rustc --edition=2021 "examples/rust/$lab.rs" -o "$out/$lab" &&
    "$out/$lab" || exit 1
done
```
