import { afterEach } from 'vitest';
import { cleanup } from './render';

afterEach(() => {
  // A test that runs in Node itself mounts nothing.
  if (typeof document !== 'undefined') {
    cleanup();
  }
});
