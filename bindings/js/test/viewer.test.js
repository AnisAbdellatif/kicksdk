import test from 'node:test';
import assert from 'node:assert/strict';

import { sdk } from './load.js';

const UUID = '00000000-0000-4000-8000-000000000001';
const types = (out) => out.actions.map((a) => JSON.parse(a.text).type);

test('a viewer session sends what Kick expects, in order', () => {
  let out = sdk.viewerOpen(900000001, 900000002, UUID, 0);
  assert.equal(JSON.parse(out.actions[0].text).data.message.vod_id, UUID);
  assert.deepEqual(types(out), ['user_event', 'channel_handshake']);
  out = sdk.viewerTick(out.state, 15001);
  assert.deepEqual(types(out), ['channel_handshake']);
  out = sdk.viewerTick(out.state, 30002);
  assert.equal(types(out)[0], 'ping'); // then the handshake that came due a moment before
});

import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { FIXTURES } from './load.js';

const recorded = (part) => {
  const dir = path.join(FIXTURES, 'viewer');
  const f = readdirSync(dir).find((n) => n.includes(part));
  return JSON.parse(readFileSync(path.join(dir, f), 'utf8'));
};
const answer = (body, status = 200) => ({ status, text: async () => body });

test('the client token is read from Kick\'s own scripts, and connectViewer opens the presence socket', async () => {
  const page = recorded('-page');
  const bundle = recorded('-bundle');
  const asked = [];
  const fetch = async (url, init) => {
    asked.push([url, init.headers]);
    if (url === page.request.url) return answer(page.response.body);
    if (url === bundle.request.url) return answer(bundle.response.body);
    if (url.endsWith('/info')) return answer(recorded('-info').response.body);
    if (url.endsWith('/viewer/v1/token')) return answer(recorded('-token').response.body);
    return answer('');
  };
  const client = await sdk.discoverViewerClientToken({ channelSlug: 'user0001', fetch });
  assert.match(client, /^0+$/); // blanked in the fixture

  const sockets = [];
  const sent = [];
  const opened = new Promise((resolve) => {
    const conn = sdk.connectViewer({
      channelSlug: 'user0001',
      fetch,
      createSocket: (url) => {
        const s = { send: (t) => sent.push(JSON.parse(t).type), close() {} };
        sockets.push([url, s]);
        queueMicrotask(() => s.onopen?.());
        return s;
      },
      onState: (up) => up && resolve(conn),
    });
  });
  const conn = await opened;
  conn.close();
  assert.match(sockets[0][0], /^wss:\/\/websockets\.kick\.com\/viewer\/v1\/connect\?token=/);
  assert.deepEqual(sent, ['user_event', 'channel_handshake']);
  const tokenCall = asked.find(([u]) => u.endsWith('/viewer/v1/token'));
  assert.equal(tokenCall[1]['x-client-token'], client);
});
