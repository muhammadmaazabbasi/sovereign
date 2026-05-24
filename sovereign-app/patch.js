const fs = require('fs');
const path = require('path');
const dirs = [
  '@react-native-async-storage/async-storage',
  '@react-native-community/masked-view',
  'react-native-gesture-handler',
  'react-native-safe-area-context',
  'react-native-screens'
];

dirs.forEach(d => {
  const p = path.join('node_modules', d, 'android', 'build.gradle');
  if (fs.existsSync(p)) {
    let content = fs.readFileSync(p, 'utf8');
    const manifestPath = path.join('node_modules', d, 'android', 'src', 'main', 'AndroidManifest.xml');
    if (fs.existsSync(manifestPath)) {
      const manifest = fs.readFileSync(manifestPath, 'utf8');
      const match = manifest.match(/package="([^"]+)"/);
      if (match && match[1]) {
        if (!content.includes('namespace')) {
          content = content.replace(/android\s*\{/, "android {\n    namespace '" + match[1] + "'");
          fs.writeFileSync(p, content);
          console.log("Patched namespace " + match[1] + " for " + d);
        }
      }
    }
  }
});
