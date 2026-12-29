#ifndef FLOXXY_CORE_H
#define FLOXXY_CORE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** Opaque simulation. Access one simulation from one caller at a time. */
typedef struct FloxxySim FloxxySim;
/** Desktop coordinates increase right and down from the main screen's top left. */
typedef struct { float x, y; } FloxxyPoint;
typedef struct { float x, y, w, h; } FloxxyRect;
typedef struct {
    FloxxyRect frame;
    float units_per_point, pixels_per_unit;
} FloxxyScreen;

typedef uint8_t FloxxyButtons;
enum { FLOXXY_LEFT = 1, FLOXXY_RIGHT = 2, FLOXXY_MIDDLE = 4 };
typedef struct {
    float dt;                  /* Seconds, clamped to 0 through 0.1. */
    FloxxyPoint pointer;
    FloxxyButtons held, pressed; /* Current buttons and downs since last step. */
    float scroll;              /* Wheel notches, positive away from the user. */
    const FloxxyScreen *screens;
    size_t screen_count;       /* Zero allows a null pointer and no bounds. */
} FloxxyInput;

typedef uint8_t FloxxyPixelOrder;
enum { FLOXXY_RGBA = 0, FLOXXY_BGRA = 1 };
/** The app supplies a fresh seed per launch, or a fixed one for tests.
 * In Swift, convert enum constants to UInt8 for one-byte fields. */
typedef struct { uint64_t seed; FloxxyPixelOrder pixel_order; } FloxxyConfig;
typedef uint8_t FloxxySize;
enum { FLOXXY_SMALL = 0, FLOXXY_MEDIUM = 1, FLOXXY_LARGE = 2 };
typedef uint8_t FloxxyBody;
enum { FLOXXY_CHICK = 0, FLOXXY_HEN = 1, FLOXXY_ROOSTER = 2 };
typedef uint16_t FloxxyChickenId;
typedef struct {
    FloxxyChickenId id;
    const char *name, *breed;
    FloxxyBody body;
} FloxxyChickenInfo;

typedef struct {
    uint32_t id;               /* Stable window id. */
    float x, y, w, h;          /* Desktop units, top left and size. */
    uint32_t width_px, height_px;
    const uint8_t *pixels;     /* Packed premultiplied rows from the top. */
    /** True for a new picture or if any pixel differs from the last step.
     * Round placement to whole screen pixels, even when reusing the pixels. */
    bool changed;
} FloxxyPicture;
typedef uint8_t FloxxySound;
enum {
    FLOXXY_CLUCK = 0, FLOXXY_PECK = 1, FLOXXY_SQUAWK = 2, FLOXXY_FLAP = 3,
    FLOXXY_CROW = 4, FLOXXY_CHEEP = 5, FLOXXY_COO = 6, FLOXXY_EGG_POP = 7
};
/** Gain is 0 to 1 before app volume. */
typedef struct { FloxxySound sound; float gain; } FloxxyCue;
/** Seconds from the start of the step, at most 0.1. Step on the next refresh
 * after input and at most once per refresh. Failed steps return 0.1. */
typedef struct { float next_in; } FloxxyStep;

/** Create a simulation, or return null on failure. Free it exactly once. */
FloxxySim *floxxy_sim_new(FloxxyConfig config);
void floxxy_sim_free(FloxxySim *sim);
/** Borrow the catalog and its NUL-terminated UTF-8 strings for the program lifetime. */
const FloxxyChickenInfo *floxxy_sim_catalog(size_t *out_count);
FloxxyChickenId floxxy_sim_chicken(const FloxxySim *sim);
/** Ignore unknown ids. A new selection clears all pictures and cues.
 * The new chicken appears on the next step. */
void floxxy_sim_set_chicken(FloxxySim *sim, FloxxyChickenId id);
FloxxySize floxxy_sim_size(const FloxxySim *sim);
/** Ignore invalid sizes. */
void floxxy_sim_set_size(FloxxySim *sim, FloxxySize size);
bool floxxy_sim_paused(const FloxxySim *sim);
void floxxy_sim_set_paused(FloxxySim *sim, bool paused);
/** Demo timings only. Desktop apps leave this off. */
void floxxy_sim_set_quick_rest(FloxxySim *sim, bool quick);
/** Advance once. Input and screens are only borrowed during the call. */
FloxxyStep floxxy_sim_step(FloxxySim *sim, const FloxxyInput *input);
/** Read all pictures after every step so no change is missed. Remove
 * windows whose id is no longer listed. */
size_t floxxy_sim_picture_count(const FloxxySim *sim);
/** A bad index returns false. On success pixels stay valid until the next mutable call on this sim. */
bool floxxy_sim_picture(const FloxxySim *sim, size_t index, FloxxyPicture *out_picture);
/** Remove the oldest cue. Returns false if none is pending. */
bool floxxy_sim_take_cue(FloxxySim *sim, FloxxyCue *out_cue);
/** Write a looping turn at time in seconds. Unknown ids show Ruby.
 * A zero or oversized box returns false. Supply at least box_px * box_px * 4 bytes. */
bool floxxy_preview(FloxxyChickenId id, float time, uint32_t box_px,
                    FloxxyPixelOrder order, uint8_t *out_pixels, size_t capacity);

#ifdef __cplusplus
}
#endif
#endif
