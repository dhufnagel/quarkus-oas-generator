# quoag

Generates `openapi.json` and `openapi.yaml` of a Quarkus project from its Java sources, byte-identical to what
`quarkus-smallrye-openapi` stores in its `store-schema-directory` during `quarkus:build`.
It neither compiles nor runs Java and takes about 0.2 s instead of the Maven/Quarkus build.

```bash
cargo build --release
target/release/quoag --project path/to/quarkus-app   # writes to the store-schema-directory
target/release/quoag --project path/to/quarkus-app --out /tmp/spec
```

`--profile` selects the Quarkus profile for `application.properties` (default `dev`).

Tested with Quarkus 3.40 and 4.0.

## How it works

- `java`: parses the sources with [jtk-parser](https://github.com/dhufnagel/jtk) and reduces the syntax tree to the
  declarations the index needs, with literal values and modifier keywords read from the source.
- `index`: a Jandex-like class index — name resolution, constant evaluation in annotations, records with
  annotation propagation by `@Target`.
- `scan`: a port of the smallrye-open-api 4.3 scanner parts Quarkus uses (JAX-RS resources, parameters, request
  bodies, responses, schemas, bean validation, schema registry), keeping its processing order, because the order
  decides component names and whether a type is written as `$ref`.
- `quarkus`: the additions of quarkus-smallrye-openapi (operation summaries, tags, security requirements with roles
  and 401/403, 400 responses, security scheme, default info), the health endpoints of quarkus-smallrye-health and
  classes excluded by the build profile.
- `writer`: Jackson's JSON pretty printer and jackson-dataformat-yaml/SnakeYAML output, including line folding.

## Limits

- SmallRye only writes JDK types such as `UUID` or `LocalTime` as `$ref` when they are in Quarkus' Jandex index.
  Quarkus indexes them as a side effect of processing beans, resources and entities; the generator approximates
  this with the types used in fields and method signatures of such classes and the field types reachable from
  the parameter and return types of REST methods (`indexed_jdk_types` in `main.rs`).
- Library classes are not read. Jackson's `JsonNode` (2 and 3) is built in (`src/index/library`), other library types
  used in REST signatures are written as plain objects.
- Constructs the port does not cover (e.g. `@JsonValue` on enums, `@JsonUnwrapped`, sub-resource locators,
  `@ApplicationPath`, `@IfBuildProperty`, `@Parameter` except for `hidden`), unknown `quarkus.smallrye-openapi.*`
  settings and custom health paths make it fail instead of writing a different document.
- Quarkus 3 adds servers to the stored document by default, so `auto-add-server` has to be `false` there.
  With Quarkus 4 the default works.
- The profile decides about `@IfBuildProfile` and `@UnlessBuildProfile`. Pass `--profile prod` to get the document of
  `quarkus:build`.

Keep the Quarkus build as the reference in CI, so a document that differs is noticed.

## Tests

`cargo test` runs quoag on each project in `tests/fixtures` and compares the output byte for byte with the
documents in its `openapi` directory, which Quarkus wrote. After changing a fixture, regenerate them in its directory
with `mvn compile quarkus:build` and delete `target`.

## Releases

Pushing a tag `vX.Y.Z` that matches the version in `Cargo.toml` builds quoag for Linux (glibc 2.17, cross-compiled
with zig), macOS and Windows, each on x86_64 and arm64, and creates a draft release with the archives and their
SHA-256 checksums.

## License

[Apache License 2.0](LICENSE). Parts are ports of smallrye-open-api, Quarkus, Jackson and SnakeYAML, see
[NOTICE](NOTICE).
