// Which kits Kit Studio finds in a folder, what it says when there are none, and what “Save for Sider” adds: node tools/kit_ordner_test.js
const fs = require('fs'), path = require('path'), assert = require('assert');
const s = fs.readFileSync(path.join(__dirname, '../web/kit_studio.html'), 'utf8');
const part = (a, b) => { const i = s.indexOf(a), j = s.indexOf(b, i); assert(i > 0 && j > i, a); return s.slice(i, j); };
const { pickKits, seeFiles, noKitText, K, siderBase, cfgGet } = new Function('const K = {};' + part('const baseOf =', 'const mkEntry =') + part('function seeFiles', 'async function* walkHandle') + part('const typeRename =', 'function saveBlob') + part('const CFG_PARTS =', 'const sdKit =') + 'return { pickKits, seeFiles, noKitText, K, siderBase, cfgGet };')();
const file = (name, text = '') => ({ name, get: async () => ({ text: async () => text }) }), names = l => l.map(f => f.name).join(' ');
const pick = async (names, cfg) => (await pickKits(names.map(name => ({ name, get: async () => ({ text: async () => cfg }) })))).map(i => i.name).sort().join(' ');
const text = (names, hidden = 0, pf = '') => { K.seen = { files: 0, tex: 0, names: [] }; K.hidden = hidden; K.pf = pf; seeFiles(K.seen, names.map(name => ({ name }))); return noKitText(); };
(async () => {
  // the game's names: only the shirt, the .png before the .ftex, whatever the case
  assert.equal(await pick(['u0101p1.ftex', 'u0101p1.png', 'u0101p1_back.ftex', 'u0101p1_name_ex.ftex', 'number.ftex']), 'u0101p1.png');
  assert.equal(await pick(['U0101P2.FTEX', 'epl_whi_leg.ftex']), 'U0101P2.FTEX');
  assert.equal(await pick(['shirt.ftex', 'other.ftex', 'config.txt'], 'KitFile=shirt'), 'shirt.ftex');
  // names of their own, .ftex and .png together, underscores
  assert.equal(await pick(['home_kit.ftex', 'home_kit.png', 'away_kit.ftex', 'home_kit_back.ftex']), 'away_kit.ftex home_kit.png');
  assert.equal(await pick(['MyShirt.FTEX']), 'MyShirt.FTEX');
  assert.equal(await pick(['Home_Kit_2627.png', 'Away_Kit_2627.PNG', 'font.png']), 'Away_Kit_2627.PNG Home_Kit_2627.png');
  assert.equal(await pick(['Leganes_1.png', 'Backa_home.png']), 'Backa_home.png Leganes_1.png');
  // an online editor's names: one kit per base name, the .png wins
  assert.equal(await pick(['p1.ftex', 'p1.png', 'p2.ftex', 'g1.png']), 'g1.png p1.png p2.ftex');
  // “Save for Sider”: kits.lua needs a config.txt that names the .ftex; without one it comes from the club's kit of that type
  const club = (ordner, haupt, variante, files) => ({ tv: { quelle: 'kitserver', ordner, haupt, variante }, sib: files });
  const clubs = [club('p1xuefa', 'p1', 'uefa', [file('config.txt', 'KitFile=x')]),
    club('p1', 'p1', '', [file('config.txt', 'Collar=5 ; 1 to 130\r\nKitFile=u0101p1 ; kit\r\nBackNumbersFile=ars_back\r\nLegNumbersFile=\r\nNameFontFile=ars_name'), file('u0101p1.ftex'), file('u0101p1_back.ftex'), file('ARS_back.ftex'), file('ars_name.ftex'), file('ars_name_ex.ftex')])];
  const single = { mainName: 'p1.png', kind: 'png', sib: [file('p1.png'), file('p1.ftex'), file('p2.ftex'), file('readme.txt')] };
  let b = await siderBase('p1', single, 101, clubs);
  assert.deepEqual([b.name, names(b.rest), names(b.from), b.how], ['u0101p1', '', 'ARS_back.ftex ars_name.ftex ars_name_ex.ftex', 'p1']);
  assert.match(b.cfg, /^Collar=5 ; 1 to 130\r\nKitFile=u0101p1 ; kit\r\nBackNumbersFile=ars_back\r\n/);
  b = await siderBase('g1', single, 71687, clubs);                                       // no goalkeeper kit to take it from
  assert.deepEqual([b.name, b.cfg, b.how], ['u71687g1', 'KitFile=u71687g1\r\n', 'short']);
  b = await siderBase('p2', { mainName: 'u0101p1.ftex', sib: [file('u0101p1.ftex'), file('u0101p1_back.ftex'), file('u0101p1_name.ftex')] }, 7, clubs);   // own parts go before the club's
  assert.deepEqual([b.name, names(b.rest), names(b.from), cfgGet(b.cfg, 'BackNumbersFile'), cfgGet(b.cfg, 'NameFontFile')], ['u0101p2', 'u0101p1_back.ftex u0101p1_name.ftex', '', 'u0101p2_back', 'u0101p2_name']);
  b = await siderBase('p3', { mainName: 'u0101p1.ftex', sib: [file('config.txt', 'KitFile=u0101p1\r\nBackNumbersFile=n\r\n'), file('n.ftex')] }, 7, clubs);   // with a config.txt of its own: that one
  assert.deepEqual([b.name, names(b.rest), b.cfg, b.how], ['u0101p3', 'n.ftex', 'KitFile=u0101p3\r\nBackNumbersFile=n\r\n', 'own']);
  // parts alone are no kit, and the message says so
  assert.equal(await pick(['u0101p1_back.ftex', 'eflnamewhi.ftex', 'numbers.png']), '');
  assert.match(text(['u0101p1_back.ftex']), /1 texture found \(u0101p1_back\.ftex\).*shirt itself/);
  assert.match(text(['readme.txt', 'x.zip']), /2 files found, but no \.ftex/);
  assert.match(text([]), /no files/);
  assert.match(text(['a.png'], 1, 'milan'), /filter “milan” hides it/);
  console.log('ok');
})().catch(e => { console.error(e.message); process.exit(1); });
