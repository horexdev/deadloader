// How many modal dialogs are open. What runs out by itself on the page under them stands still meanwhile.

class Modals {
  open = $state(0);
}

export const modals = new Modals();
