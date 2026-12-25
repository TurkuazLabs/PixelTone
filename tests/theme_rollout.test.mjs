// Dosya Yolu: REPO_ROOT/tests/theme_rollout.test.mjs
// Amac: Tema adayinin UI token ve tema secim davranisini dogrulamak
// Modul - Test JavaScript
// Version: 1.2.2
// Aciklama: Uc temayi, sistem tercihini ve CSS girislerini test eder
// Bagimli Oldugu Katman: View | Service
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {themeService} from '../frontend/services/theme_service.js';

test('explicit modes and system event preserve preference and clean listener', () => {
  let listener = null;
  const query={matches:false, addEventListener:(_,f)=>{listener=f}, removeEventListener:(_,f)=>{assert.equal(f,listener); listener=null}};
  globalThis.matchMedia = ()=>query;
  globalThis.document={documentElement:{dataset:{}}};
  for (const mode of ['light','dark','turkuaz']) {
    assert.equal(themeService.apply(mode), mode);
    assert.deepEqual(document.documentElement.dataset,{theme:mode,themePreference:mode});
  }
  assert.equal(themeService.apply('invalid'),'light');
  assert.equal(themeService.getPreference(),'system');
  query.matches=true; listener();
  assert.equal(document.documentElement.dataset.theme,'dark');
  assert.equal(themeService.apply('turkuaz'),'turkuaz');
  assert.equal(listener,null);
});

test('all three consumed UI styles use exact pinned palette and role mapping', () => {
  const styles=readFileSync(new URL('../frontend/views/theme-tokens.css',import.meta.url),'utf8');
  const roles=['background','surface','surface-muted','text','text-muted','primary','on-primary','accent','border','focus','success','warning','error','info'];
  const expected=[
    [':root','#F5F5F7 #FFFFFF #ECECEF #1D1D1F #5B5B60 #005DB8 #FFFFFF #0A84FF #787880 #0055A5 #166534 #92400E #B91C1C #1D4ED8'],
    [':root[data-theme="dark"]','#202020 #2B2B2B #383838 #F5F5F5 #C8C8C8 #8EC5FF #101B2A #60CDFF #8C8C8C #9BCBFF #86EFAC #FDE68A #FCA5A5 #93C5FD'],
    [':root[data-theme="turkuaz"]','#E9FBF9 #FFFFFF #CCFBF1 #115E59 #475569 #0F766E #FFFFFF #0D9488 #0F766E #115E59 #166534 #92400E #B91C1C #1D4ED8'],
  ];
  for(const [mode,hex] of expected) {
    const body=styles.split(mode+' {')[1].split('}')[0];
    roles.forEach((r,i)=>assert(body.includes('--pt-ui-'+r+': '+hex.split(' ')[i]+';')));
  }
  for(const file of ['app','picker','splash']){
    assert(readFileSync(new URL('../frontend/views/'+file+'.css',import.meta.url),'utf8').includes('@import "./theme-tokens.css";'));
  }
  const app=readFileSync(new URL('../frontend/views/app.css',import.meta.url),'utf8');
  assert.match(app,/color: var\(--pt-on-primary\);\s*background: var\(--pt-primary\)/);
  assert.match(app,/focus-visible[\s\S]*outline: 2px solid var\(--pt-focus\)/);
});
