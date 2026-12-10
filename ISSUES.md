# Issues

This document lists the issues with code that already exists.

## Scrape

- Loosen the `Fn` bounds of the scrape fns to `FnOnce` & `FnMut`, which accept more closures.
    - `only`, `optional`, & `WebSource::scrape` call it once & `all` calls it in a loop.

## Docs

- Add `# Errors` sections to the fallible public fns.
- Move the inline `Note:` text of `get` into a `# Note` section without wrapped lines.
- Fix the docs of `set_user_agent` & `with_user_agent`, which name a `value` param.

## Cargo

- Turn off the default features of `scraper`, which build the `getopts` dep of its binary.
