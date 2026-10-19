# Draft [open]: which tag governs Shamir–Howard A's range, and does its unit's tier reach the pack?

**For:** civic-infrastructure, `parameter/shamir-howard-exponential-break-model-a.yml` (at `3fa22e6`)
**Status:** draft. Nothing has been written to civic-infrastructure.

## What the pack says

The pack exports A as an observed range, 0.05–0.15 in `1/yr`, at `[verified]`. It quotes the
`lower`/`upper` properties as the span, and as the tier span:

> 0.031–0.033 ([Kleiner and Rajani 2002](…) Table 2) [verified]

That tag closes the sentence about the Ottawa-Carleton fit, which the node says lies *below*
the range. The tag that governs the range is the one on the Kutyłowska sentence:
"Coefficient 'a' varies in the range of 0.05 - 0.15", … §3) [verified].

The tier is the same either way, so no value in the engine is wrong. But the citation points
a reader at the wrong claim.

## The unit's tier

The node holds two claims about the unit:

- Kleiner and Rajani print A in year⁻¹ `[verified]`.
- That per year is Shamir and Howard's own unit, not the reviewers' convention, is
  `[inference]`.

The engine converts the range by its unit. The pack at `1a45f70` carried A at `[inference]`
for its unit. The pack at `3fa22e6` carries it at `[verified]` and drops the inference.

## Proposed questions

1. Should the engine pack's tier span for a property-held value be the tag on the sentence
   that states that value? Here, that is the Kutyłowska sentence, not the nearest tag before
   the properties block.
2. When a parameter's unit rests on an `[inference]` and its value on a `[verified]` claim,
   which tier should the pack give it? The engine surfaces `[inference]` values in its debug
   and tuning tools, so the choice decides whether A is flagged there.
