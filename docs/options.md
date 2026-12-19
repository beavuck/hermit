## Options

You can always run `hermit --help` for all command-line options

| Flag                                  | Default   | Description                                                                     |
|---------------------------------------|-----------|---------------------------------------------------------------------------------|
| `--specs <files...>`                  | --        | One or more (comma-separated) spec files to load (conflicts with `--specs-dir`) |
| `--specs-dir <dir>`                   | --        | Directory of spec files to load (conflicts with `--specs`)                      |
| `--port <port>`                       | `8532`    | Port to listen on                                                               |
| `--min-items <n>`                     | `1`       | Minimum items in generated arrays                                               |
| `--max-items <n>`                     | `20`      | Maximum items in generated arrays                                               |
| `--use-examples`                      | `false`   | Use `example` fields from schemas instead of generating random data             |
| `--page-params <names...>`            | see below | Page index query param names (comma-separated); replaces the built-in names     |
| `--page-size-params <names...>`       | see below | Page size query param names (comma-separated); replaces the built-in names      |
| `--cors-allowed-origins <origins...>` | `*`       | Allowed CORS origins; `*` for all, or a comma-separated list                    |

The built-in paging names are `page`, `pageNumber`, `pageIndex`, `pageOffset` for the page index, and `size`,
`pageSize`, `itemsPerPage`, `perPage`, `per_page`, `limit` for the page size. Setting either flag replaces the built-in
names for that role only. See [Paging](../README.md#-paging).

Every flag can also be set via the corresponding environment variable -- see below.

## Environment variables

| Variable                      | Equivalent flag          |
|-------------------------------|--------------------------|
| `HERMIT_SPECS`                | `--specs`                |
| `HERMIT_SPECS_DIR`            | `--specs-dir`            |
| `HERMIT_PORT`                 | `--port`                 |
| `HERMIT_MIN_ITEMS`            | `--min-items`            |
| `HERMIT_MAX_ITEMS`            | `--max-items`            |
| `HERMIT_USE_EXAMPLES`         | `--use-examples`         |
| `HERMIT_PAGE_PARAMS`          | `--page-params`          |
| `HERMIT_PAGE_SIZE_PARAMS`     | `--page-size-params`     |
| `HERMIT_CORS_ALLOWED_ORIGINS` | `--cors-allowed-origins` |
