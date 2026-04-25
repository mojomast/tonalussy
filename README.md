# Tonal

Tonal is a Rust/Axum web app for practicing functional harmony. It treats the circle of fifths as a harmonic map, Roman numerals as a key-independent blueprint, and cadences as musical punctuation.

## Features

- Static interactive HTML home page at `/`.
- Circle-of-fifths key map endpoint.
- Built-in Rust music theory engine for:
  - pitch-class parsing including sharps/flats/enharmonics,
  - major and natural-minor diatonic triads,
  - chord parsing,
  - Roman numeral analysis,
  - tonic/subdominant/dominant/secondary/borrowed/unknown function classification,
  - authentic, plagal, deceptive, and half cadence detection,
  - progression transposition.
- Practice endpoint for cadence and transposition exercises.
- Grading endpoint for cadence/transposition answers.

## Install

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd ~/builds/tonal
cargo build
```

## Run

```bash
cd ~/builds/tonal
PORT=3000 cargo run
```

Open <http://localhost:3000>.

## Test

```bash
cd ~/builds/tonal
cargo test
cargo build --release
```

## API

### Health

```bash
curl http://localhost:3000/health
```

### Circle of fifths

```bash
curl http://localhost:3000/api/circle
```

Returns 12 circle nodes with major key, relative minor, pitch class, and adjacent-key neighbors.

### Key map / diatonic triads

```bash
curl 'http://localhost:3000/api/key?key=C'
curl 'http://localhost:3000/api/key?key=A%20minor'
```

### Analyze a progression

```bash
curl -X POST http://localhost:3000/api/analyze \
  -H 'content-type: application/json' \
  -d '{"key":"C","progression":["C","G","Am","F"]}'
```

Example output includes Roman numerals `I V vi IV`, harmonic functions, explanations, and detected cadences when present.

Secondary and borrowed examples:

```bash
curl -X POST http://localhost:3000/api/analyze \
  -H 'content-type: application/json' \
  -d '{"key":"C","progression":["D7","G","C"]}'

curl -X POST http://localhost:3000/api/analyze \
  -H 'content-type: application/json' \
  -d '{"key":"C","progression":["Bb","F","C"]}'
```

### Transpose a progression

```bash
curl -X POST http://localhost:3000/api/transpose \
  -H 'content-type: application/json' \
  -d '{"from_key":"C","to_key":"Eb","progression":["C","G","Am","F"]}'
```

Returns transposed chords (`Eb Bb Cm Ab`) plus the original Roman numeral blueprint.

### Generate practice

```bash
curl -X POST http://localhost:3000/api/exercise \
  -H 'content-type: application/json' \
  -d '{"exercise_type":"cadence","key":"C","seed":0}'
```

Exercise types:

- `cadence`: identify authentic, plagal, deceptive, or half cadence.
- `transposition`: identify Roman numerals before transposing.

### Grade practice

```bash
curl -X POST http://localhost:3000/api/grade \
  -H 'content-type: application/json' \
  -d '{"exercise_type":"cadence","key":"C","progression":["Dm","G","C"],"answer":["authentic"]}'
```

## Design Notes

`src/lib.rs` contains all domain/business logic and is independently unit-tested. `src/main.rs` contains the Axum router, HTTP handlers, and embedded HTML. Integration tests call the Axum service directly with `tower::ServiceExt`, avoiding external network clients.
