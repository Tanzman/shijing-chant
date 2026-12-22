// [CHIMERA-MANDARIN-CUSTOM] Regression for the chant header following the mouth's word key.
import { describe, expect, test } from "bun:test";
import { spokenCharacterForLine, type ChantLine } from "../src/ui/chant/spokenText.ts";

const guanju: ChantLine[] = [
  { start: 0, end: 4.364, original: "关关雎鸠，在河之洲。" },
  { start: 4.844, end: 9.527, original: "窈窕淑女，君子好逑。" },
];

describe("chant original text follows the mouth", () => {
  test("moves with each spoken syllable, skips punctuation and crosses phrase boundaries", () => {
    expect(spokenCharacterForLine(guanju, 0, 0)).toEqual({ character: "关", index: 0 });
    expect(spokenCharacterForLine(guanju, 0, 1)).toEqual({ character: "关", index: 1 });
    expect(spokenCharacterForLine(guanju, 0, 2)).toEqual({ character: "雎", index: 2 });
    expect(spokenCharacterForLine(guanju, 0, 4)).toEqual({ character: "在", index: 5 });
    expect(spokenCharacterForLine(guanju, 1, 8)).toEqual({ character: "窈", index: 0 });
    expect(spokenCharacterForLine(guanju, 1, 12)).toEqual({ character: "君", index: 5 });
  });

  test("has no active character outside a phrase's spoken syllables", () => {
    expect(spokenCharacterForLine(guanju, 0, 8)).toBeNull();
    expect(spokenCharacterForLine(guanju, -1, 0)).toBeNull();
  });
});
