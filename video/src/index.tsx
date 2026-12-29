import { Composition, registerRoot, staticFile } from 'remotion'
import type { Plan, Take } from './data'
import { Explainer } from './Explainer'

/** "Explainer" is the bare film. "Captioned" has the words in a band below the screen. */
const Root = () => <>{[false, true].map(captions => <Composition
  key={String(captions)} id={captions ? 'Captioned' : 'Explainer'} component={Explainer}
  width={1920} height={1080} fps={60} durationInFrames={1}
  defaultProps={{ plan: null, captions } as Take}
  calculateMetadata={async () => {
    const plan = await fetch(staticFile('birds/plan.json')).then(r => r.json() as Promise<Plan>)
    return { durationInFrames: plan.frames, props: { plan, captions } }
  }}
/>)}</>
registerRoot(Root)
