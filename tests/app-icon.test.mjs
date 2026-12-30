import test from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const root = process.cwd()

function parseIco(buf) {
	assert.equal(buf.readUInt16LE(0), 0, 'ICO reserved must be 0')
	assert.equal(buf.readUInt16LE(2), 1, 'ICO type must be 1')
	const count = buf.readUInt16LE(4)
	const entries = []
	for (let i = 0; i < count; i++) {
		const base = 6 + i * 16
		const rawW = buf[base]
		const rawH = buf[base + 1]
		const width = rawW === 0 ? 256 : rawW
		const height = rawH === 0 ? 256 : rawH
		const bitCount = buf.readUInt16LE(base + 6)
		const size = buf.readUInt32LE(base + 8)
		const offset = buf.readUInt32LE(base + 12)
		assert.ok(offset + size <= buf.length, `ICO frame ${i} out of bounds`)
		const bihSize = buf.readUInt32LE(offset)
		const bihWidth = buf.readInt32LE(offset + 4)
		const bihHeight = buf.readInt32LE(offset + 8)
		const bihBits = buf.readUInt16LE(offset + 14)
		const compression = buf.readUInt32LE(offset + 16)
		assert.equal(bihSize, 40, `ICO frame ${i} must use BITMAPINFOHEADER`)
		assert.equal(bihWidth, width)
		assert.equal(bihHeight, height * 2)
		assert.equal(bihBits, 32)
		assert.equal(compression, 0, `ICO frame ${i} must be uncompressed DIB`)
		// Check bottom-left corner pixel (first BGRA pixel) is transparent
		const cornerAlpha = buf[offset + 40 + 3]
		assert.equal(cornerAlpha, 0, `ICO frame ${width}x${height} corner must be transparent`)
		entries.push({ width, height, bitCount, size })
	}
	return entries
}

test('Windows app icon.ico puts 256x256 first so Tauri never upscales 16x16', async () => {
	const buf = await readFile(join(root, 'apps/app/icons/icon.ico'))
	const entries = parseIco(buf)
	assert.equal(entries.length, 10)
	assert.equal(entries[0].width, 256, 'Entry 0 must be 256x256 for tauri-codegen default_window_icon')
	assert.equal(entries[0].height, 256)
	const widths = entries.map((e) => e.width)
	assert.deepEqual(widths, [256, 128, 96, 64, 48, 40, 32, 24, 20, 16])
})

test('favicon.ico puts 48x48 first with all standard sizes', async () => {
	const buf = await readFile(join(root, 'apps/app/icons/favicon.ico'))
	const entries = parseIco(buf)
	assert.deepEqual(
		entries.map((e) => e.width),
		[48, 32, 16],
	)
})
