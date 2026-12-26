// mREMOTE : « Ouvrir au démarrage », par un agent de lancement de l'utilisateur
// (~/Library/LaunchAgents), sans démon ni autorisation système. `open -g` ne prend jamais le
// focus : conforme à la règle « mode silencieux ».
import 'dart:io';

const _label = 'fr.starbudweiser.mremote.startup';

File _plist() => File(
    '${Platform.environment['HOME']}/Library/LaunchAgents/$_label.plist');

String _appPath() {
  // Platform.resolvedExecutable : .../mREMOTE.app/Contents/MacOS/mREMOTE
  final exe = Platform.resolvedExecutable;
  final i = exe.indexOf('.app/');
  return i < 0 ? exe : exe.substring(0, i + 4);
}

bool launchAtLoginEnabled() => _plist().existsSync();

Future<void> setLaunchAtLogin(bool enabled) async {
  final file = _plist();
  if (!enabled) {
    if (file.existsSync()) {
      await Process.run('launchctl', ['bootout', 'gui/${await _uid()}/$_label']);
      file.deleteSync();
    }
    return;
  }
  file.parent.createSync(recursive: true);
  file.writeAsStringSync('''<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>$_label</string>
<key>ProgramArguments</key><array><string>/usr/bin/open</string><string>-g</string><string>${_appPath()}</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
''');
  await Process.run('launchctl', ['bootstrap', 'gui/${await _uid()}', file.path]);
}

Future<String> _uid() async {
  final r = await Process.run('id', ['-u']);
  return (r.stdout as String).trim();
}
