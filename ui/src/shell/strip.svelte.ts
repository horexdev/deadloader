// Who shows the strip of notices: the shell under the screen, or a screen with a side panel, which places it itself
// under its main column so that the panel keeps the full height.

class Strip {
  /** Screens on display that show the strip themselves. */
  owners = $state(0);
}

export const strip = new Strip();
