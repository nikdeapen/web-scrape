# Issues

This document lists the issues with code that already exists.

## Cache

- Cache writes are not atomic; a crash mid-write leaves a truncated file that later reads as a valid hit.
- Cache file names are the base-64 of the url, capping usable urls at ~183 chars against the 255 byte `NAME_MAX`.

## Source

- The url fragment is stripped for downloads but kept in the cache key, causing duplicate downloads & cache entries.
