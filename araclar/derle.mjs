// Uygulamayı derler ve tek dosya olarak proje klasörüne koyar: node araclar/derle.mjs
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { DERLEME, KOK, ciktiKlasoru } from './ortak.mjs';

const HEDEF = path.join(KOK, 'SocialWorkbench.exe');
if (spawnSync('cargo', ['build', '--release'], { cwd: KOK, stdio: 'inherit', env: DERLEME }).status !== 0) process.exit(1);
try {
  fs.copyFileSync(path.join(ciktiKlasoru(), 'release', 'social-workbench.exe'), HEDEF);
} catch (e) {
  console.error(
    e.code === 'EBUSY' || e.code === 'EPERM'
      ? 'Uygulama açık olduğu için dosya değiştirilemedi. Kapatıp yeniden çalıştır.'
      : e.message,
  );
  process.exit(1);
}
console.log(`Hazır: ${HEDEF} (${(fs.statSync(HEDEF).size / 1048576).toFixed(1)} MB)`);
