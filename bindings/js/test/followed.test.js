import test from 'node:test';
import assert from 'node:assert/strict';

import { sdk } from './load.js';

test('fetchAllFollowed: pages 3 times, dedupes, and returns channels in order', async () => {
  const asked = [];
  const fakeFetch = async (url, init) => {
    asked.push([init.method, url]);
    const u = new URL(url);
    const cursor = u.searchParams.get('cursor');
    const ch = (id) => ({
      channel_id: id,
      channel_slug: `s${id}`,
      user_username: `u${id}`,
      is_live: false,
    });
    if (!cursor) {
      return {
        status: 200,
        text: async () =>
          JSON.stringify({
            channels: [1, 2, 3, 4, 5].map(ch),
            nextCursor: 5,
          }),
      };
    }
    if (cursor === '5') {
      return {
        status: 200,
        text: async () =>
          JSON.stringify({
            channels: [5, 6, 7, 8, 9].map(ch),
            nextCursor: 10,
          }),
      };
    }
    if (cursor === '10') {
      return {
        status: 200,
        text: async () =>
          JSON.stringify({
            channels: [10, 11].map(ch),
            nextCursor: null,
          }),
      };
    }
    return { status: 404, text: async () => '{}' };
  };

  const channels = await sdk.fetchAllFollowed({
    session: 'sess',
    fetch: fakeFetch,
  });

  assert.equal(channels.length, 11);
  assert.deepEqual(
    channels.map((c) => c.channel_id),
    Array.from({ length: 11 }, (_, i) => i + 1),
  );
  assert.equal(asked.length, 3);
});

test('fetchAllFollowed: guards and errors', async () => {
  // Cursor not advancing
  const cursorStuckFetch = async () => ({
    status: 200,
    text: async () =>
      JSON.stringify({
        channels: [{ channel_id: 1, channel_slug: 's1' }],
        nextCursor: 5,
      }),
  });
  await assert.rejects(
    () => sdk.fetchAllFollowed({ session: 'sess', fetch: cursorStuckFetch }),
    /followed: cursor did not advance \(5 -> 5\)/,
  );

  // Max pages
  const infiniteFetch = async (url) => {
    const cursor = parseInt(new URL(url).searchParams.get('cursor') || '0', 10);
    return {
      status: 200,
      text: async () =>
        JSON.stringify({
          channels: [{ channel_id: cursor + 1, channel_slug: `s${cursor}` }],
          nextCursor: cursor + 5,
        }),
    };
  };
  await assert.rejects(
    () => sdk.fetchAllFollowed({ session: 'sess', fetch: infiniteFetch, maxPages: 2 }),
    /followed: more than 2 pages; stopping/,
  );

  // 401 error propagates
  const unauthFetch = async () => ({
    status: 401,
    text: async () => JSON.stringify({ message: 'Unauthenticated.' }),
  });
  await assert.rejects(
    () => sdk.fetchAllFollowed({ session: 'sess', fetch: unauthFetch }),
    (e) => e.status === 401,
  );
});
