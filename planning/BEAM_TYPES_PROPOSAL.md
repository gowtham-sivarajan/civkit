# Beam type expansion — initial proposal

> **Provenance:** OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`) · drafted 2026-12-07

This is a starting point for the next structural calculation discussion. It does not approve or implement a new
calculation. Each type still needs a qualifying openly licensed worked reference and an accepted descriptor before
implementation (D-18, D-20).

## Suggested order

1. **Cantilever beam.** A fixed end and a free end are a useful, statically determinate next support condition. Keep v1
   to one full-span downward UDL and one downward point load at a specified distance from the fixed end. Reuse the
   current beam's unit, load-sign, stiffness and requested-deflection conventions where they remain accurate. Return the
   fixed-end reactions, maximum absolute shear, maximum absolute bending moment and their stations; consider deflection
   at a requested station as the first serviceability output.
2. **Overhanging simply supported beam.** This is also statically determinate and addresses beams that extend past one
   or both supports. Settle whether the span input means total beam length or support spacing before choosing a source
   case or API.
3. **Fixed-ended single-span beam.** This introduces end moments and support-rotation constraints; it needs a worked
   example that checks the compatibility solution as well as the final extrema.
4. **Continuous beam.** Keep this as a later stiffness-method calculation under [FP-18](FEATURE_PROPOSALS.md#fp-18--continuous-beam-and-2d-frame-stiffness-module).
   Several spans and support settlements materially expand the solver and input model. Plane frames remain out of this
   proposal.

## Design guardrails

- Give each support condition its own calculation ID and descriptor. Do not turn the current simply supported
  calculator into a general beam solver before the smaller cases establish stable inputs and output conventions.
- Keep sign conventions explicit. The current simply supported case has downward loads and positive sagging moment;
  cantilevers and overhangs can produce hogging moments, so their result should report the signed moment at the station
  of greatest absolute magnitude.
- Share small, tested mechanics helpers only after at least two beam types need the same exact operation. Keep the
  support reactions and load-case formulas visible in each calculation trace.
- Before implementation, find and register an openly licensed worked example that prints enough reactions, shear and
  moment values to verify the result numerically. Prefer an example that also prints deflection if that output is in
  scope. Add the independent re-derivation and test fixture before adding the descriptor.

## Next decision

Start with the cantilever candidate and collect one or two qualifying references. Then agree the load-model boundary,
outputs and trace before writing code. The overhanging, fixed-ended and continuous cases can follow separate references
and scope decisions.
