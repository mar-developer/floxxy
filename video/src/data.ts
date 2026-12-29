// What the timing script and the bird renderer wrote for this take.
export type Word = { text: string; start: number; end: number }
export type Shot = { from: number; frames: number; captions: Word[][]; parts: [number, number][] }
/** A caption, in seconds of the film. */
export type Cue = { start: number; end: number; breakAfter: number | null; words: Word[] }
export type Plan = { rate: number; frames: number; shots: Shot[]; cues: Cue[] }
/** Picture, pointer x and y, bird x and y, then the picture fading out and how much of it is left. */
export type Frame = [number, number, number, number, number, number?, number?]
export type Birds = {
  wide: number
  high: number
  names: { at: number; name: string; breed: string }[]
  clicks: { at: number; x: number; y: number }[]
  boxes: [number, number, number, number][]
  frames: Frame[]
}
export type Take = { plan: Plan | null; captions: boolean }

/** Pixels in the video for each point of the desktop. */
export const SCALE = 1.5
export const COLOUR = { ink: '#35291f', orange: '#ffb332', rust: '#a44820', cream: '#fffbed', sky: '#bde8fb' }
