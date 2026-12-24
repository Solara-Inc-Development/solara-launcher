// Run on the built desktop frontend. No network or native app is used.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const path = require('node:path')
const dist = path.resolve(__dirname, '../apps/app-frontend/dist')

async function check(browser, { width, theme, mode }) {
  const page = await browser.newPage({
    viewport: { width, height: width === 1100 ? 700 : 800 },
    timezoneId: 'UTC',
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
      const groups = JSON.parse(sessionStorage.getItem('test.groups')) || {
        world1: ['group:keep'],
      }
      window.groups = groups
      window.calls = {}
      window.requestedFrames = 0
      const raf = window.requestAnimationFrame
      window.requestAnimationFrame = (cb) => {
        window.requestedFrames++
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
              extra_launch_args: [],
              custom_env_vars: [],
              memory: { maximum: 4096 },
              hooks: {},
              game_resolution: [1280, 720],
              pending_update_toast_for_version: null,
              onboarding_completed: true,
            }
          if (n === 'instance_set_group_memberships') {
            for (const update of args.updates)
              groups[update.instance_id] = update.group_ids
            sessionStorage.setItem('test.groups', JSON.stringify(groups))
            return
          }
          if (n === 'instance_get') {
            const list =
              await window.__TAURI_INTERNALS__.invoke('instance_list')
            return list.find((i) => i.id === args.instanceId)
          }
          if (n === 'instance_get_linked_modpack_info') return null
          if (n === 'process_get_by_instance_id') return []
          if (n === 'logs_get_live_log_buffer') return ''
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
                  synced_options: { resource_packs: false, data_packs: false },
                  group_ids: groups['world' + i] ?? [],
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
          if (n === 'version') return '0.0.118'
          if (n === 'get_os') return 'Windows'
          if (n === 'listen') return ++id
          if (n === 'jre_get_max_memory') return 16384
          if (/^(is_|should_)/.test(n)) return false
          if (/creds|default_user|opening_command|active_user/.test(n))
            return null
          if (n === 'get_app_update_status')
            return {
              alpha: Boolean(window.alpha),
              canSwitch: true,
              currentVersion: 'V-0.0.118',
              stage: 'up-to-date',
            }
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
  await page.evaluate(() => (window.requestedFrames = 0))
  await page.waitForTimeout(2000)
  const info = await page.evaluate(() => ({
    frames: window.requestedFrames,
    animations: document
      .getAnimations()
      .filter((a) => a.playState === 'running').length,
    weather: document
      .querySelector('.weather')
      .getAnimations({ subtree: true })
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
  assert.ok(info.js > 0)
  assert.equal(info.canvas, mode === 'empty' ? 0 : 1)
  // Only the six CSS layers on the visible landscape may run continuously.
  assert.equal(info.animations, info.weather)
  assert.equal(info.weather, mode === 'empty' ? 0 : 6)
  if (mode === 'empty') {
    assert.ok(info.frames < 5)
  }
  assert.equal(info.overflow, 0)
  assert.equal(
    await page.locator('.solara-quickplay-card').count(),
    mode === 'empty' ? 0 : 4,
  )
  if (mode !== 'empty') {
    const coverSources = await page
      .locator('.solara-quickplay-card .landscape img')
      .evaluateAll((els) => els.map((el) => el.getAttribute('src')))
    assert.equal(new Set(coverSources).size, 4)
    await page.locator('.welcome-heading').waitFor()
    await page.locator('.solara-news-lead').first().waitFor()
    await page.locator('.solara-update-card').first().waitFor()
  }
  if (mode === 'guest') {
    const accents = () =>
      page.locator('.solara-pixel-pop, .solara-travel').count()
    const sceneButton = page.locator('.scene-button')
    await sceneButton.press('Enter')
    assert.equal(await accents(), 1)
    await page.keyboard.press('Escape')
    await page.waitForTimeout(490)
    assert.equal(await accents(), 0)
    await page.emulateMedia({ reducedMotion: 'reduce' })
    await sceneButton.press('Enter')
    assert.equal(await accents(), 0)
    await page.keyboard.press('Escape')
    await page.emulateMedia({ reducedMotion: 'no-preference' })
    const atmospheric = () =>
      page
        .locator('.weather')
        .evaluate((el) => el.getAnimations({ subtree: true }).length)
    await page.evaluate(() => window.dispatchEvent(new Event('blur')))
    assert.equal(await atmospheric(), 0)
    await page.locator('.preview-player canvas').waitFor({ state: 'detached' })
    await page.evaluate(() => (window.requestedFrames = 0))
    await page.waitForTimeout(400)
    assert.ok((await page.evaluate(() => window.requestedFrames)) < 5)
    await page.evaluate(() => window.dispatchEvent(new Event('focus')))
    assert.equal(await atmospheric(), 6)
    await page.locator('.preview-player canvas').waitFor()
    const sky = () => page.locator('.world-art img').last().getAttribute('src')
    await page.clock.setFixedTime(new Date('2026-12-24T11:30:00Z'))
    await page.evaluate(() => window.dispatchEvent(new Event('focus')))
    await page.waitForTimeout(650)
    const daylight = await sky()
    await page.clock.setFixedTime(new Date('2026-12-24T21:30:00Z'))
    await page.evaluate(() => window.dispatchEvent(new Event('focus')))
    await page.waitForTimeout(650)
    const night = await sky()
    assert.notEqual(night, daylight)
    const scenery = page.getByRole('button', { name: 'Change scenery' })
    for (const label of ['Moonlight', 'Daylight', 'Lookout', 'Sunset']) {
      await scenery.click()
      await page.waitForTimeout(250)
      if (label === 'Moonlight') await snap('picker')
      await page.getByRole('button', { name: label, exact: true }).click()
      await page.waitForTimeout(650)
      if (label === 'Lookout') {
        assert.equal(await atmospheric(), 4)
        assert.equal(await page.locator('.weather .beacon').count(), 1)
        assert.equal(
          await page
            .locator('.world-art img')
            .last()
            .evaluate((el) => el.naturalWidth),
          576,
        )
      }
      if (label === 'Moonlight') assert.equal(await sky(), night)
      if (label === 'Daylight') assert.equal(await sky(), daylight)
      await snap(label)
    }
    assert.equal(
      await page.evaluate(() => localStorage.getItem('solara.home.scene')),
      'dusk',
    )
    const weatherControls = page.getByRole('group', {
      name: 'Background effects',
    })
    for (const weather of ['Snow', 'Rain', 'Off', 'Natural']) {
      await scenery.click()
      await weatherControls
        .getByRole('button', { name: weather, exact: true })
        .click()
      await page.keyboard.press('Escape')
      await page.waitForTimeout(350)
      assert.equal(
        await page.evaluate(() =>
          localStorage.getItem('solara.scenery.effect'),
        ),
        weather,
      )
      if (weather === 'Off') assert.equal(await atmospheric(), 0)
      else {
        assert.equal(await atmospheric(), 6)
        if (weather !== 'Natural') {
          const drops = page.locator('.precipitation .near')
          assert.notEqual(
            await drops.evaluate((e) => getComputedStyle(e).backgroundImage),
            'none',
          )
          await snap(weather)
        }
      }
    }
    const sunset = await sky()
    assert.notEqual(sunset, night)
    await page.getByLabel('Choose instance').click()
    await page
      .locator('.instance-list button')
      .filter({ hasText: 'Willow Creek' })
      .click()
    assert.equal(await page.locator('h1').first().textContent(), 'Willow Creek')
    await page.locator('.play-main').click()
    await page.locator('.play-main').filter({ hasText: 'Stop' }).click()
    await page.getByRole('button', { name: 'Select Creative Workshop' }).click()
    await page
      .getByRole('button', { name: 'Favorite Creative Workshop' })
      .click()
    await page.locator('.quick-star[aria-pressed=true]').waitFor()
    assert.deepEqual(await page.evaluate(() => window.groups.world1), [
      'group:keep',
      'group:favorites',
    ])
    await page.locator('.shelf-filters').getByText('Favorites').click()
    assert.equal(await page.locator('.solara-quickplay-card').count(), 1)
    await page.locator('.shelf-filters').getByText('Recent').click()
    const card = page.locator('.solara-quickplay-card').first()
    await card.getByRole('button', { name: 'Play' }).click()
    await card.getByRole('button', { name: 'Stop' }).click()
    await card.getByRole('button', { name: 'Play' }).waitFor()
    await page.keyboard.press('Control+k')
    await page.locator('.solara-search-dropdown').waitFor()
    await page.keyboard.press('ArrowDown')
    assert.equal(
      await page.evaluate(() => document.activeElement.tagName),
      'BUTTON',
    )
    await page.keyboard.press('Escape')
    await page.locator('.solara-launchpad-tile').first().scrollIntoViewIfNeeded()
    await page.waitForTimeout(250)
    await snap('home-below')
    await page.getByRole('button', { name: 'Next updates' }).click()
    await page.locator('.pager-count').filter({ hasText: '2 /' }).waitFor()
    await page.getByRole('button', { name: 'Previous updates' }).click()
    await page.locator('.pager-count').filter({ hasText: '1 /' }).waitFor()
    await page.locator('.solara-hero').scrollIntoViewIfNeeded()
    await page.waitForTimeout(200)
    await page.locator('.app-grid-navbar [href="/library"]').click()
    assert.equal(await page.locator('.solara-travel').count(), 1)
    await page.locator('.solara-library-card').first().waitFor()
    await page.waitForTimeout(550)
    await page.mouse.move(550, 455)
    await page.waitForTimeout(350)
    await snap('library')
    const headerEffects = () =>
      page
        .locator('.library-land .desk-art .tail')
        .evaluate((el) => getComputedStyle(el).animationName)
    const harbour = () =>
      page
        .locator('.harbour .airship')
        .evaluate((el) => getComputedStyle(el).animationName)
    assert.notEqual(await harbour(), 'none')
    assert.ok((await page.locator('.harbour svg').boundingBox()).height > 64)
    assert.notEqual(await headerEffects(), 'none')
    const mill = page.locator('[aria-label="Manage Willow Creek"]')
    const rotor = () =>
      mill
        .locator('.sails')
        .evaluate((el) => getComputedStyle(el).animationName)
    await mill.hover()
    assert.notEqual(await rotor(), 'none')
    await page.evaluate(() => window.dispatchEvent(new Event('blur')))
    assert.equal(await harbour(), 'none')
    assert.equal(await headerEffects(), 'none')
    assert.equal(await rotor(), 'none')
    await page.evaluate(() => window.dispatchEvent(new Event('focus')))
    const play = page.locator('.library-action button').first()
    await play.waitFor()
    assert.equal(await play.evaluate((el) => getComputedStyle(el).opacity), '1')
    await page
      .getByRole('button', { name: 'Change cover for Creative Workshop' })
      .click()
    await page.locator('.cover-picker[open]').waitFor()
    await page.waitForTimeout(480)
    await snap('covers')
    const embers = page.getByRole('button', { name: 'Embers' })
    const art = await embers.locator('img').getAttribute('src')
    await embers.click()
    assert.equal(
      await page
        .locator('[aria-label="Manage Creative Workshop"] img')
        .getAttribute('src'),
      art,
    )
    assert.equal(
      await page
        .locator('.quick-instance-item[href="/instance/world1"] img')
        .getAttribute('src'),
      art,
    )
    assert.ok((await page.locator('.quick-instance-item').count()) > 1)
    await page.getByRole('button', { name: 'List view' }).click()
    await page.locator('.library-grid.rows').waitFor()
    await page.locator('.favorites-filter').click()
    assert.equal(await page.locator('.solara-library-card').count(), 1)
    await page.locator('.favorites-filter').click()
    await page.waitForTimeout(480)
    await snap('list')
    await page.getByRole('button', { name: 'Grid view' }).click()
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
    assert.equal(await harbour(), 'none')
    assert.equal(await headerEffects(), 'none')
    assert.notEqual(
      await page
        .locator('.preferences-title .desk-art .sway')
        .evaluate((el) => getComputedStyle(el).animationName),
      'none',
    )
    const picker = page.getByRole('group', { name: 'Home scenery' })
    await weatherControls.getByRole('button', { name: 'Snow' }).click()
    await picker.getByRole('button', { name: 'Moonlight' }).click()
    await page.waitForTimeout(600)
    assert.equal(
      await page.evaluate(() => localStorage.getItem('solara.home.scene')),
      'night',
    )
    await picker.getByRole('button', { name: 'Sunset' }).click()
    await page
      .locator(
        '.motion-row [role=switch], .motion-row button, .motion-row input',
      )
      .first()
      .click()
    assert.equal(
      await page.evaluate(() => localStorage.getItem('solara.reduce-motion')),
      'true',
    )
    assert.equal(await accents(), 0)
    assert.equal(
      await page
        .locator('.preferences-title .desk-art .sway')
        .evaluate((el) => getComputedStyle(el).animationName),
      'none',
    )
    const developer = page
      .locator('.solara-app-settings-tab')
      .filter({ hasText: 'Developer Options' })
    const toggle = page.getByRole('switch', { name: 'Alpha releases' })
    const settingsSearch = page.getByLabel('Find settings')
    await settingsSearch.fill('alpha')
    assert.equal(await page.locator('.solara-app-settings-tab').count(), 1)
    await settingsSearch.press('Enter')
    await settingsSearch.fill('')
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
    await page.evaluate(() => {
      window.alpha = true
    })
    await page.locator('.solara-app-settings-tab').first().click()
    await toggle.waitFor({ state: 'detached' })
    await developer.click()
    await toggle.waitFor()
    await page.locator('[role=switch][aria-checked=true]').waitFor()
    await toggle.click()
    await page.getByText(/Close Minecraft and finish/).waitFor()
    assert.equal(await page.evaluate(() => window.targetAlpha), false)
    await page.getByRole('button', { name: 'Close settings' }).click()
    await page
      .getByRole('button', { name: 'Show Redstone Lab on Home' })
      .click()
    await page
      .locator('.solara-hero h1')
      .filter({ hasText: 'Redstone Lab' })
      .waitFor()
    await page.reload()
    await page
      .locator('html[data-reduce-motion][data-scenery-effect=Snow]')
      .waitFor({ state: 'attached' })
    await page
      .locator('.solara-hero h1')
      .filter({ hasText: 'Redstone Lab' })
      .waitFor()
    await page.locator('.splash-screen').waitFor({ state: 'hidden' })
    await page.locator('.quick-star[aria-pressed=true]').waitFor()
    assert.equal(await sky(), sunset)
    assert.equal(await atmospheric(), 0)
    assert.equal(
      await page
        .locator('[aria-label="Select Creative Workshop"] img')
        .getAttribute('src'),
      art,
    )
    // With Reduce Motion enabled, Home keeps the calm static fallback instead of a WebGL loop.
    await page.locator('.preview-player .preview-fallback').waitFor()
    assert.equal(await page.locator('.preview-player canvas').count(), 0)
    await snap('preview')
    await page.locator('.preview-control').click()
    await page.locator('.preview-player').waitFor({ state: 'detached' })
    // The shorter dashboard can fit entirely on screen at desktop sizes.
    await page.setViewportSize({ width: 880, height: 540 })
    await page
      .locator('.app-viewport')
      .evaluate((el) => (el.scrollTop = el.scrollHeight))
    await snap('news')
    await page.setViewportSize({ width, height: 800 })
    async function checkIdle(label) {
      await page.waitForTimeout(650)
      await page.evaluate(() => (window.requestedFrames = 0))
      await page.waitForTimeout(1000)
      const frames = await page.evaluate(() => window.requestedFrames)
      console.log(label, frames)
      assert.ok(frames < 5)
    }
    await checkIdle('Frames after preview closed')
    await page.locator('.app-grid-navbar [href="/screenshots"]').click()
    await page.waitForTimeout(850)
    await snap('gallery')
    await page.locator('.app-grid-navbar [href="/skins"]').click()
    await page.locator('.solara-pedestal-card canvas').waitFor()
    await page.waitForTimeout(800)
    await page.mouse.move(780, 420)
    await page.waitForTimeout(350)
    await snap('studio')
    const backdrop = page.getByRole('button', { name: 'Scenery', exact: true })
    assert.equal(await page.locator('.model-sky').getAttribute('src'), sunset)
    await backdrop.click()
    await page.locator('.model-sky').waitFor({ state: 'detached' })
    await backdrop.click()
    await page.locator('.model-sky').waitFor()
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
    const packs = page.getByLabel('Search modpacks', { exact: true })
    await packs.fill('Redstone')
    await page.getByRole('button', { name: 'Save search', exact: true }).click()
    await packs.clear()
    await page.locator('.saved-searches button').first().click()
    assert.equal(await packs.inputValue(), 'Redstone')
    await page.getByLabel('Remove saved search Redstone').click()
    await page.locator('.saved-searches').waitFor({ state: 'detached' })
    await page.locator('.quick-instance-item[href="/instance/world1"]').click()
    await page.locator('.packs-empty').waitFor()
    await page.mouse.move(5, 15)
    await page.waitForTimeout(650)
    assert.equal(await page.locator('.profile-art').getAttribute('src'), art)
    await snap('instance')
    await page
      .locator('.solara-instance-header [aria-label^="Instance settings"]')
      .click()
    await page.locator('.solara-inst-settings').waitFor()
    await page.waitForTimeout(500)
    await snap('instance-settings')
    await page.getByLabel('Close instance settings').click()
    await page.locator('.solara-instance-tabs [href$="/logs"]').click()
    await page.locator('.log-desk').waitFor()
    await page.waitForTimeout(650)
    await snap('console')
    await page.locator('.solara-instance-tabs [href$="/screenshots"]').click()
    await page.locator('.instance-workspace .empty-gallery').waitFor()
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
    await page.waitForTimeout(450)
    await snap('create')
    await page.getByText('Configure setup', { exact: true }).click()
    await page.waitForTimeout(650)
    await snap('setup')
    assert.equal(await page.locator('.solara-setup-card:visible').count(), 0)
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
