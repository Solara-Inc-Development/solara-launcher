// Only prereleases. The default updater and the website catalog are never written here.
import { createHash } from 'node:crypto'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { githubReleaseAssetUrl, verifyMinisign, verifyPe } from './release-lib.mjs'
import { allowsTestingPreview } from './preview-policy.mjs'

export function parseChannelTag(tag) {
  const match = /^(alpha|base)-V-(0\.0\.([1-9]\d*))$/.exec(tag)
  if (!match || !Number.isSafeInteger(+match[3]) || +match[3] < 111) {
    throw new Error('Expected a versioned Alpha or Standard testing tag')
  }
  const [, channel, version, number] = match
  return { channel, version, number, signedVersion: version + (channel === 'alpha' ? '-alpha' : '') }
}

const readJson = async file => JSON.parse(await readFile(file, 'utf8'))

export async function prepareChannel(tag, candidateDir, output) {
  const { channel, version, signedVersion } = parseChannelTag(tag)
  const record = await readJson(`builds/channels/${tag}.json`)
  const candidate = await readJson(join(candidateDir, 'candidate.json'))
  if (!allowsTestingPreview(await readJson('docs/engine-migration.json')) ||
      record.tag !== tag || candidate.commit !== record.commit ||
      candidate.state !== 'unsigned-testing-candidate' || candidate.acceptance !== false ||
      candidate.distributionMode !== 'standalone-x64' || candidate.internalVersion !== version ||
      candidate.publicVersion !== 'V-' + version || !record.notes?.trim() ||
      !Number.isFinite(Date.parse(record.publishedAt))) {
    throw new Error('Candidate does not match the reviewed testing release')
  }
  const exe = await readFile(join(candidateDir, 'solaralauncher.exe'))
  const source = await readFile(join(candidateDir, 'source.zip'))
  for (const [file, bytes] of [['solaralauncher.exe', exe], ['source.zip', source]]) {
    const digest = createHash('sha256').update(bytes).digest('hex')
    if (digest !== record.sha256[file] || digest !== candidate.artifacts[file].sha256 ||
        bytes.length !== candidate.artifacts[file].size) {
      throw new Error('Unexpected candidate bytes for ' + file)
    }
  }
  verifyPe(exe)
  if (source.readUInt32LE(0) !== 0x04034b50) throw new Error('Expected exact source ZIP')
  verifyMinisign(exe, record.signature, await readFile('apps/app/updater.pub', 'utf8'), signedVersion)
  const manifest = {
    version, channel, pub_date: record.publishedAt, notes: record.notes,
    platforms: { 'windows-x86_64': { url: githubReleaseAssetUrl(tag), signature: record.signature } },
  }
  await mkdir(output, { recursive: true })
  for (const [name, data] of Object.entries({
    'solaralauncher.exe': exe,
    'solaralauncher.exe.sig': record.signature,
    'source.zip': source,
    'latest.json': JSON.stringify(manifest, null, 2) + '\n',
    'notes.md': record.notes + '\n\nWindows x64 testing build. Windows gameplay and in-place restart still need device testing. The inherited launcher engine and its notices remain included. Exact corresponding source is in source.zip.\n',
  })) await writeFile(join(output, name), data)
  return manifest
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await prepareChannel(...process.argv.slice(2))
}
