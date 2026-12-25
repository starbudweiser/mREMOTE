// mREMOTE : feuille « Ajouter » et voyant En ligne (maquette validée).
import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/desktop/widgets/mremote_ui.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:get/get.dart';

const _port = 21118;

/// Vrai si mREMOTE répond à cette adresse (« hôte » ou « hôte:port »).
Future<bool> _reachable(String address) async {
  if (address.isEmpty) return false;
  var host = address;
  var port = _port;
  final colon = address.lastIndexOf(':');
  if (colon > 0 && address.indexOf(':') == colon) {
    host = address.substring(0, colon);
    port = int.tryParse(address.substring(colon + 1)) ?? _port;
  }
  try {
    final socket = await Socket.connect(host, port,
        timeout: const Duration(milliseconds: 1500));
    socket.destroy();
    return true;
  } catch (_) {
    return false;
  }
}

/// « ● En ligne » ou « ○ Éteint », revérifié toutes les 15 secondes.
class MRemoteStatus extends StatefulWidget {
  final String id;
  const MRemoteStatus({Key? key, required this.id}) : super(key: key);

  @override
  State<MRemoteStatus> createState() => _MRemoteStatusState();
}

class _MRemoteStatusState extends State<MRemoteStatus> {
  bool? _online;
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    _check();
    _timer = Timer.periodic(const Duration(seconds: 15), (_) => _check());
  }

  @override
  void didUpdateWidget(MRemoteStatus old) {
    super.didUpdateWidget(old);
    if (old.id != widget.id) {
      _online = null;
      _check();
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  Future<void> _check() async {
    final id = widget.id;
    var online = await _reachable(id);
    if (!online) {
      online = await _reachable(
          bind.mainGetPeerOptionSync(id: id, key: 'mremote-vpn'));
    }
    if (mounted && id == widget.id) setState(() => _online = online);
  }

  @override
  Widget build(BuildContext context) {
    if (_online == null) return const SizedBox(width: 72);
    final s = Socle(context);
    final color = _online!
        ? Color(s.dark ? 0xFF30D158 : 0xFF276038)
        : s.muted;
    return SizedBox(
      width: 72,
      child: Text(
        '${_online! ? '●' : '○'} ${translate(_online! ? 'mremote_online' : 'mremote_offline')}',
        maxLines: 1,
        style: TextStyle(fontSize: 12, color: color),
      ),
    );
  }
}

void showAddDeviceDialog() {
  final name = TextEditingController();
  final home = TextEditingController();
  final vpn = TextEditingController();
  var favorite = true;
  var error = '';

  gFFI.dialogManager.show((setState, close, context) {
    final s = Socle(context);

    Future<void> submit() async {
      final address = home.text.trim();
      final other = vpn.text.trim();
      if (address.isEmpty || address.contains(' ') || other.contains(' ')) {
        setState(() => error = translate('mremote_add_error'));
        return;
      }
      await bind.mainSetPeerOption(id: address, key: 'mremote-added', value: 'Y');
      // Un champ laissé vide ne doit pas effacer ce qu'un appareil déjà connu avait.
      if (name.text.trim().isNotEmpty) {
        await bind.mainSetPeerAlias(id: address, alias: name.text.trim());
      }
      if (other.isNotEmpty) {
        await bind.mainSetPeerOption(id: address, key: 'mremote-vpn', value: other);
      }
      if (favorite) {
        final favs = (await bind.mainGetFav()).toList();
        if (!favs.contains(address)) {
          favs.add(address);
          await bind.mainStoreFav(favs: favs);
        }
      }
      bind.mainLoadRecentPeers();
      bind.mainLoadFavPeers();
      close();
    }

    Widget field(String label, TextEditingController controller,
            {bool focus = false}) =>
        Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(translate(label),
                style: TextStyle(fontSize: 12, color: s.muted)),
            const SizedBox(height: 5),
            TextField(
              controller: controller,
              autofocus: focus,
              autocorrect: false,
              style: TextStyle(fontSize: 13, color: s.strong),
              decoration: InputDecoration(
                isDense: true,
                filled: true,
                fillColor: s.control,
                border: OutlineInputBorder(
                    borderSide: BorderSide.none,
                    borderRadius: BorderRadius.circular(3)),
                contentPadding:
                    const EdgeInsets.symmetric(horizontal: 12, vertical: 9),
              ),
              onSubmitted: (_) => submit(),
            ),
          ],
        ).marginOnly(bottom: 10);

    return CustomAlertDialog(
      title: Text(translate('mremote_add_title')),
      contentBoxConstraints: const BoxConstraints(maxWidth: 480),
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          field('mremote_name', name, focus: true),
          field('mremote_addr_home', home),
          field('mremote_addr_vpn', vpn),
          Row(children: [
            Expanded(
                child: Text(translate('mremote_add_fav'),
                    style: TextStyle(fontSize: 13, color: s.text))),
            Switch(
              value: favorite,
              activeColor: s.strong,
              activeTrackColor: s.accent,
              onChanged: (v) => setState(() => favorite = v),
            ),
          ]),
          if (error.isNotEmpty)
            Text(error,
                style: const TextStyle(fontSize: 12, color: Color(0xFFFF453A))),
        ],
      ),
      actions: [
        socleButton(context, 'Cancel', close),
        socleButton(context, 'mremote_add', submit, primary: true),
      ],
      onCancel: close,
    );
  });
}
