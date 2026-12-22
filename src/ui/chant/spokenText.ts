export interface ChantLine {
  start: number;
  end: number;
  original?: string;
}

const isSpokenCharacter = (character: string) => /[\p{L}\p{N}]/u.test(character);

function spokenCharacterCount(text: string): number {
  return Array.from(text).filter(isSpokenCharacter).length;
}

function spokenCharacterOffset(text: string, ordinal: number): number {
  let seen = 0;
  const characters = Array.from(text);
  for (let index = 0; index < characters.length; index++) {
    if (!isSpokenCharacter(characters[index])) continue;
    if (seen === ordinal) return index;
    seen++;
  }
  return -1;
}

/** The character in lineIndex whose spoken-syllable ordinal matches mouthKey. */
export function spokenCharacterForLine(
  lines: readonly ChantLine[],
  lineIndex: number,
  mouthKey: number
): { character: string; index: number } | null {
  if (lineIndex < 0 || lineIndex >= lines.length) return null;
  const original = lines[lineIndex].original ?? "";
  const syllablesBeforeLine = lines
    .slice(0, lineIndex)
    .reduce((count, line) => count + spokenCharacterCount(line.original ?? ""), 0);
  const index = spokenCharacterOffset(original, mouthKey - syllablesBeforeLine);
  if (index < 0) return null;
  return { character: Array.from(original)[index], index };
}
