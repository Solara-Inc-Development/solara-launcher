import { test } from 'node:test'
import assert from 'node:assert/strict'
import { parseChannelTag } from '../scripts/prepare-channel.mjs'

test('test channels cannot select ordinary, malformed or pre-switch tags', () => {
  for (const tag of ['V-0.0.115', 'alpha-channel', 'alpha-V-0.0.0111', 'base-V-0.0.110',
    'base-V-0.0.111/../', 'alpha-V-0.0.111-beta', 'alpha-V-0.0.9999999999999999999']) {
    assert.throws(() => parseChannelTag(tag))
  }
})

test('Alpha and Standard signatures are not interchangeable', () => {
  assert.deepEqual(parseChannelTag('alpha-V-0.0.111'), {
    channel: 'alpha', version: '0.0.111', number: '111', signedVersion: '0.0.111-alpha',
  })
  assert.equal(parseChannelTag('base-V-0.0.111').signedVersion, '0.0.111')
})

test('White theme does not apply the username text mask to the entire window', async () => {
  const { readFile } = await import('node:fs/promises')
  const home = await readFile(new URL('../apps/app-frontend/src/pages/Index.vue', import.meta.url), 'utf8')
  assert.doesNotMatch(home, /:global\(\.light-mode\)\s+\.solara-username-text/)
})
