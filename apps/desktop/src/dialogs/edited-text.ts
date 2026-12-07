/** A text box's value and selection; start === end is a cursor. */
export interface EditedText {
  readonly text: string;
  readonly start: number;
  readonly end: number;
}
