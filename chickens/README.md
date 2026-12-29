# Chickens

The chickens live here as data files, and are built into the core.

- `bodies/` has the three bodies: `hen.toml`, `rooster.toml` and `chick.toml`. A body is the shape of a chicken: how long, how round and how far apart its parts are. `hen.toml` explains every number.
- `breeds/` has one file for each breed. A breed names a hen, a rooster and a chick, gives each its colours and, if they differ from the body's own, the sizes of its parts.

A new breed is a new file in `breeds/`, with no code. Copy `rhode-island-red.toml` and change `name`, the three names and the colours. Set `order` to the next free number: the apps remember a chicken by its place in the list, so a breed keeps its number for good. For a breed with a different build, add sizes to a chicken:

```toml
[hen.sizes]
# 1 is what the body has. 0 leaves out any of the first five.
comb = 0.4
wattles = 0.6
tail = 0.6
cape = 1.0
wings = 1.0
plump = 1.1         # how round the body is
neck = 0.8          # how far the head is held from the body
legs = 0.8          # how long the legs are; the body comes down with them

# These are not there unless a breed asks for them.
fluff = 1.0         # loose feathers all over, from 0 to 1
crest = 1.0         # a pom-pom on the head, not counted in the height
crest_sweep = 0.8   # how far back it is swept, from 0 to 1
muff = 1.0          # fluffy cheeks in the colour of the cape, round a bare face
cushion = 1.0       # a round cushion, for a breed with tail = 0
leg_feathers = 1.0  # feathers down to the toes
comb_flop = 100     # how far the comb falls over to the left, in degrees
walnut = 1.0        # a low round comb, for a breed with comb = 0
earlobes = 1.0      # needs an `earlobe` colour
bib = 1.0           # face, breast and belly in the colour of the cape, for a chick
```

A mistake in one of these files stops the build with a message that names the file and the field.

To look at the result without opening a window:

```sh
cargo run --release -p floxxy-studio -- sheet --out sheet.png
cargo run --release -p floxxy-studio -- help
```

A change to a body or to the Rhode Island Red also changes the stored picture checksums. `core/examples/store_checksums.rs` says how to renew them.

These files are not covered by the MIT licence. All rights are reserved; see [LICENSE-ART.md](../LICENSE-ART.md).
