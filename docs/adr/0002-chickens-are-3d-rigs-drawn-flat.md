# Chickens are 3D rigs drawn flat by code, not frames

Each chicken is a 3D skeleton with rounded volumes, seen from above at a fixed tilt and filled with flat colour by our own code at run time. We chose this over side-view shapes and over frames drawn ahead of time because a chicken that chases the pointer anywhere on screen has to turn to face any direction, and because a breed then costs colours and part sizes instead of a new set of drawings. Mar chose it on 2026-12-28 after pointing out that the original Cat Cursor is 3D in this sense.

## Considered options

- Side view only: simpler to draw, but the chicken can only face left or right and slides when the pointer moves up or down.
- Frames drawn ahead of time (pixel art or illustrated): needs many directions per move per breed. One remix bakes about 1,600 frames per cat; another ships a 48 MB art pack.

## Consequences

- There are no animation frame files. A chicken is data (bones, volumes, colours) plus motion code, and both the Mac and Windows apps must draw the same data the same way.
- The rig and motion code is ours. The original engine's code is not MIT and is not reused; neither are the cats' proportions or look.
- Generated images are for concept art, the icon and the web page, not for the animation itself.
