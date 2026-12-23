// Run on the built desktop frontend. No network or native app is used.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const path = require('node:path')
const dist = path.resolve(__dirname, '../apps/app-frontend/dist')

async function check(browser, { width, theme, mode }) {
  const page = await browser.newPage({
    viewport: { width, height: width === 1100 ? 700 : 800 },
    reducedMotion: mode === 'empty' ? 'reduce' : 'no-preference',
  })
  const errors = []
  let bootstrapRequests = 0
  page.on('pageerror', (e) => {
    console.error(e.message)
    errors.push(e.message)
  })
  page.setDefaultTimeout(25000)
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url())
    if (url.pathname === '/v1/launcher/bootstrap') bootstrapRequests++
    if (
      url.origin !== 'http://localhost' ||
      !(url.pathname === '/' || /^\/assets\/[\w.-]+$/.test(url.pathname))
    )
      return route.abort()
    if (!require('node:fs').existsSync(path.join(dist, url.pathname))) {
      errors.push(url.pathname)
      return route.abort()
    }
    return route.fulfill({
      path: path.join(dist, url.pathname === '/' ? 'index.html' : url.pathname),
    })
  })
  await page.addInitScript(
    ({ theme, mode }) => {
      let id = 0
      let running = []
      window.calls = {}
      window.frames = 0
      const raf = window.requestAnimationFrame
      window.requestAnimationFrame = (cb) => {
        window.frames++
        return raf(cb)
      }
      window.__TAURI_OS_PLUGIN_INTERNALS__ = {
        os_type: 'windows',
        platform: 'windows',
      }
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} }
      window.__TAURI_INTERNALS__ = {
        metadata: {
          currentWindow: { label: 'main' },
          currentWebview: { label: 'main' },
        },
        convertFileSrc: () => '',
        transformCallback: () => ++id,
        unregisterCallback() {},
        invoke: async (command, args) => {
          const n = command.split('|').pop()
          window.calls[n] = (window.calls[n] || 0) + 1
          if (command.startsWith('plugin:http')) throw Error('offline fixture')
          if (n === 'settings_get')
            return {
              theme,
              feature_flags: {},
              pending_update_toast_for_version: null,
              onboarding_completed: true,
            }
          if (n === 'instance_list')
            return mode === 'empty'
              ? []
              : [
                  'Willow Creek',
                  'Creative Workshop',
                  'Redstone Lab',
                  'Sky Islands',
                ].map((name, i) => ({
                  id: 'world' + i,
                  name,
                  created: '2026-12-10',
                  loader: ['fabric', 'vanilla', 'forge', 'quilt'][i],
                  game_version: '1.21.4',
                  install_stage: 'installed',
                  groups: [],
                  submitted_time_played: 900,
                  recent_time_played: 0,
                }))
          if (n === 'instance_run')
            running = [{ instance_id: args.instanceId, uuid: 'fixture' }]
          if (n === 'instance_kill') running = []
          if (n === 'process_get_all') return running
          if (n === 'get_users' && mode === 'account')
            return [{ profile: { id: 'local', name: 'River' } }]
          if (n === 'version') return '0.0.110'
          if (n === 'get_os') return 'Windows'
          if (n === 'listen') return ++id
          if (n === 'jre_get_max_memory') return 16384
          if (/^(is_|should_)/.test(n)) return false
          if (/creds|default_user|opening_command|active_user/.test(n))
            return null
          if (n === 'get_app_update_status')
            return { alpha: Boolean(window.alpha), canSwitch: true, currentVersion: 'V-0.0.111', stage: 'up-to-date' }
          if (n === 'switch_release_channel') {
            window.targetAlpha = args.alpha
            throw new Error('Launcher busy')
          }
          if (n === 'check_app_update') return { status: 'up_to_date' }
          return []
        },
      }
    },
    { theme, mode },
  )
  await page.goto('http://localhost/')
  const snap = async (name) => {
    if (process.env.SOLARA_SCREENSHOTS)
      await page.screenshot({
        path: path.join(process.env.SOLARA_SCREENSHOTS, name + '.png'),
      })
  }
  await page.locator('.solara-home-root').waitFor()
  await page.locator('.splash-screen').waitFor({ state: 'hidden' })
  await page.waitForTimeout(2400)
  await snap(mode)
  await page.evaluate(() => (window.frames = 0))
  await page.waitForTimeout(2000)
  const info = await page.evaluate(() => ({
    frames: window.frames,
    animations: document
      .getAnimations()
      .filter((a) => a.playState === 'running').length,
    canvas: document.querySelectorAll('canvas').length,
    js: performance
      .getEntriesByType('resource')
      .filter((e) => e.name.endsWith('.js'))
      .reduce((n, e) => n + e.decodedBodySize, 0),
    reads: window.calls.process_get_all,
    settings: window.calls.settings_get,
    overflow:
      document.querySelector('.app-viewport').scrollWidth -
      document.querySelector('.app-viewport').clientWidth,
  }))
  console.log(mode, info)
  assert.equal(bootstrapRequests, 1)
  assert.equal(info.settings, 1)
  assert.equal(info.reads, 1)
  assert.equal(info.canvas, 0)
  assert.equal(info.animations, 0)
  assert.ok(info.frames < 5)
  assert.equal(info.overflow, 0)
  assert.equal(
    await page.locator('.solara-quickplay-card').count(),
    mode === 'empty' ? 0 : 4,
  )
  if (mode === 'guest') {
    const card = page.locator('.solara-quickplay-card').first()
    await card.getByRole('button', { name: 'Play' }).click()
    await card.getByRole('button', { name: 'Stop' }).click()
    await card.getByRole('button', { name: 'Play' }).waitFor()
    await page.keyboard.press('Control+k')
    await page.locator('.solara-search-dropdown').waitFor()
    await page.keyboard.press('Escape')
    await page.locator('.app-grid-navbar [href="/library"]').click()
    await page.locator('.solara-library-card').first().waitFor()
    await page.waitForTimeout(550)
    await page.mouse.move(550, 455)
    await page.waitForTimeout(350)
    await snap('library')
    await page.getByLabel('Search instances', { exact: true }).fill('Redstone')
    assert.equal(await page.locator('.solara-library-card').count(), 1)
    assert.equal(
      await page.evaluate(() => window.calls.process_get_by_instance_id || 0),
      0,
    )
    await page.locator('.app-grid-navbar [aria-label="Settings"]').click()
    await page.locator('.solara-app-settings-shell').waitFor()
    await page.locator('.solara-app-settings-content > *').first().waitFor()
    await page.waitForTimeout(550)
    await snap('settings')
    const developer = page.locator('.solara-app-settings-tab').filter({ hasText: 'Developer Options' })
    const toggle = page.getByRole('switch', { name: 'Alpha releases' })
    await developer.click()
    await toggle.waitFor()
    assert.equal(await toggle.getAttribute('aria-checked'), 'false')
    await page.waitForTimeout(400)
    await snap('developer')
    await page.getByRole('button', { name: 'Check for updates' }).click()
    await page.getByText('You’re up to date.', { exact: true }).waitFor()
    await toggle.click()
    await page.getByText(/Close Minecraft and finish/).waitFor()
    assert.equal(await page.evaluate(() => window.targetAlpha), true)
    assert.equal(await toggle.getAttribute('aria-checked'), 'false')
    await page.evaluate(() => { window.alpha = true })
    await page.locator('.solara-app-settings-tab').first().click()
    await toggle.waitFor({ state: 'detached' })
    await developer.click()
    await toggle.waitFor()
    await page.locator('[role=switch][aria-checked=true]').waitFor()
    await toggle.click()
    await page.getByText(/Close Minecraft and finish/).waitFor()
    assert.equal(await page.evaluate(() => window.targetAlpha), false)
    await page.getByRole('button', { name: 'Close settings' }).click()
    await page.locator('.app-grid-navbar [href="/"]').click()
    await page.locator('.preview-control').click()
    await page.locator('.preview-player canvas').waitFor()
    await page.waitForTimeout(650)
    await snap('preview')
    await page
      .locator('.app-viewport')
      .evaluate((el) => (el.scrollTop = el.scrollHeight))
    await page.locator('.preview-player').waitFor({ state: 'detached' })
    await snap('news')
    async function checkIdle(label) {
      await page.waitForTimeout(650)
      await page.evaluate(() => (window.frames = 0))
      await page.waitForTimeout(1000)
      const frames = await page.evaluate(() => window.frames)
      console.log(label, frames)
      assert.ok(frames < 5)
    }
    await checkIdle('Frames after preview closed')
    await page.locator('.app-grid-navbar [href="/skins"]').click()
    await page.locator('.solara-pedestal-card canvas').waitFor()
    await page.waitForTimeout(800)
    await page.mouse.move(780, 420)
    await page.waitForTimeout(350)
    await snap('studio')
    await page.evaluate(() => window.dispatchEvent(new Event('blur')))
    await page
      .locator('.solara-pedestal-card canvas')
      .waitFor({ state: 'detached' })
    await checkIdle('Frames with Studio unfocused')
    await page.evaluate(() => window.dispatchEvent(new Event('focus')))
    await page.locator('.solara-pedestal-card canvas').waitFor()
    await page.locator('.app-grid-navbar [href="/browse/modpack"]').click()
    await page.getByRole('tablist', { name: 'Modpack source' }).waitFor()
    await page.waitForTimeout(550)
    await snap('browse')
  }
  if (mode === 'account') {
    await page.locator('.solara-account-pill').click()
    await page
      .getByText('Add more accounts', { exact: false })
      .first()
      .waitFor()
    await page.keyboard.press('Escape')
  }
  if (mode === 'empty') {
    await page
      .locator('.solara-empty-launchpad')
      .getByRole('button', { name: 'Create Instance' })
      .click()
    await page.getByRole('dialog').first().waitFor()
  }
  assert.deepEqual(errors, [])
  await page.close()
}

async function main() {
  const browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH,
    args: ['--enable-unsafe-swiftshader'],
  })
  try {
    await check(browser, { width: 1280, theme: 'oled', mode: 'guest' })
    await check(browser, { width: 1100, theme: 'light', mode: 'empty' })
    await check(browser, { width: 1440, theme: 'light', mode: 'account' })
  } finally {
    await browser.close()
  }
}
main().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
