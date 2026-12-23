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
