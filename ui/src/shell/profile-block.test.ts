import { describe, expect, it } from 'vitest';
import type { GameStatus, LibraryView } from '../lib/api';
import { gameStatus, profileBlock } from './profile-block';

const library = (more: Partial<LibraryView> = {}): LibraryView => ({
  selected_profile: 'Evening',
  applied_profile: 'Evening',
  pending: false,
  pending_count: 0,
  mods: [],
  conflicts: [],
  ...more,
});
const found: GameStatus = { running: false, root: 'D:\\SteamLibrary\\Deadlock', installations: 1 };
const running: GameStatus = { ...found, running: true };
const missing: GameStatus = { running: false, root: null, installations: 0 };

const block = (count: number, game: GameStatus | null = found, applying = false) =>
  profileBlock({ library: library({ pending_count: count }), game, applying });

describe('the profile block', () => {
  it('says "In the game" and offers nothing when nothing waits', () => {
    const { profile, waiting } = block(0);
    expect(profile).toEqual({ name: 'Evening', state: 'In the game', pending: false, label: 'Profile Evening · In the game' });
    expect(waiting).toBeUndefined();
  });

  it('says "Not in the game yet" and offers to see and to apply what waits', () => {
    const { profile, waiting } = block(4);
    expect(profile).toMatchObject({ state: 'Not in the game yet', pending: true, label: 'Profile Evening · Not in the game yet' });
    expect(waiting).toEqual({
      count: '4',
      see: 'See 4 changes',
      apply: { label: 'Apply', reason: undefined, busy: false, unavailable: false },
    });
    expect(block(1).waiting?.see).toBe('See 1 change');
  });

  it('gives no number when another profile is in the game: all the mods change, not one thing', () => {
    for (const applied_profile of ['Default', null]) {
      const view = library({ applied_profile, pending: true, pending_count: 1 });
      const { profile, waiting } = profileBlock({ library: view, game: found, applying: false });
      expect(profile.state).toBe('Not in the game yet');
      expect(waiting).toMatchObject({ count: undefined, see: 'See changes', apply: { label: 'Apply' } });
    }
  });

  it('counts what waits, not which profile was applied: an empty profile never applied has nothing to put in', () => {
    const view = library({ applied_profile: null, pending_count: 0 });
    expect(profileBlock({ library: view, game: found, applying: false }).profile.pending).toBe(false);
  });

  it('can’t apply while the game runs, or without the game folder, and says what to do', () => {
    expect(block(2, running).waiting).toMatchObject({
      see: 'See 2 changes',
      apply: { label: 'Apply', reason: 'Close Deadlock to apply the changes', unavailable: true },
    });
    expect(block(2, missing).waiting?.apply).toMatchObject({
      reason: 'Deadlock wasn’t found. Choose the game folder to apply changes',
      unavailable: true,
    });
  });

  it('is busy while an apply runs', () => {
    expect(block(2, found, true).waiting?.apply).toMatchObject({ label: 'Applying…', busy: true });
  });

  it('claims nothing about the game when Deadlock wasn’t found and nothing waits', () => {
    const { profile, waiting } = block(0, missing);
    expect(profile.state).toBeUndefined();
    expect(profile.label).toBe('Profile Evening · Deadlock not found');
    expect(waiting).toBeUndefined();
  });

  it('claims nothing when the library could not be read', () => {
    const { profile, waiting } = profileBlock({ library: null, game: found, applying: false });
    expect(profile).toEqual({ name: 'Profiles', state: undefined, pending: false, label: 'Profiles' });
    expect(waiting).toBeUndefined();
  });
});

describe('the game in the status line', () => {
  it('is on its drive', () => {
    expect(gameStatus(found)).toEqual({
      state: 'found',
      text: 'Deadlock on D:',
      title: 'Deadlock found · D:\\SteamLibrary\\Deadlock. Click to open Settings → Game',
    });
  });

  it('is only found when its path has no drive', () => {
    expect(gameStatus({ ...found, root: '\\\\nas\\games\\Deadlock' }).text).toBe('Deadlock found');
  });

  it('is running, or missing', () => {
    expect(gameStatus(running)).toMatchObject({ state: 'running', text: 'Deadlock is running' });
    expect(gameStatus(missing)).toEqual({
      state: 'missing',
      text: 'Deadlock not found',
      title: 'Deadlock not found. Click to open Settings → Game',
    });
    expect(gameStatus(null).state).toBe('missing');
  });
});
