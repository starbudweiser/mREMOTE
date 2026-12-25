// mREMOTE : couleurs et briques Socle (maquette validée maquettes/maquettes.html).
import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';

class Socle {
  final bool dark;
  Socle(BuildContext context)
      : dark = Theme.of(context).brightness == Brightness.dark;

  Color _c(int d, int l) => Color(dark ? d : l);
  Color get bg => _c(0xFF131316, 0xFFECE3D0);
  Color get card => _c(0xFF1C1C1F, 0xFFF7F1E3);
  Color get side => _c(0xFF232327, 0xFFF7F1E3);
  Color get control => _c(0xFF2C2C31, 0xFFE1D6BD);
  Color get selected => _c(0xFF35353A, 0xFFDBCDAE);
  Color get line => _c(0xFF303035, 0xFFD6C9AB);
  Color get text => _c(0xFFE4DCCB, 0xFF2B2619);
  Color get strong => _c(0xFFF3EAD8, 0xFF1C180E);
  Color get muted => _c(0xFFA29C90, 0xFF5C533D);
  Color get accent => const Color(0xFF0369A1);
  Color get onAccent => _c(0xFFF3EAD8, 0xFFFFFFFF);
  Color get brand => _c(0xFFF08A52, 0xFFB0480F);

  BoxDecoration box(Color color) => BoxDecoration(
      color: color,
      border: Border.all(color: line),
      borderRadius: BorderRadius.circular(4));
}

/// Bouton Socle : 108 px au moins, angles de 3 px.
Widget socleButton(BuildContext context, String label, VoidCallback onPressed,
    {bool primary = false}) {
  final s = Socle(context);
  return TextButton(
    style: TextButton.styleFrom(
      backgroundColor: primary ? s.accent : s.control,
      foregroundColor: primary ? s.onAccent : s.text,
      minimumSize: const Size(108, 32),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(3)),
    ),
    onPressed: onPressed,
    child: Text(translate(label),
        style: const TextStyle(fontSize: 13, fontWeight: FontWeight.w500)),
  );
}

/// Titre de page, actions alignées à droite.
Widget socleTitle(BuildContext context, String title, List<Widget> actions) {
  final s = Socle(context);
  return Row(children: [
    Expanded(
      child: Text(translate(title),
          style: TextStyle(
              fontSize: 18, fontWeight: FontWeight.bold, color: s.strong)),
    ),
    ...actions,
  ]);
}

/// Bandeau de 52 px : les boutons de fenêtre du Mac, puis le nom.
class SocleBand extends StatelessWidget {
  const SocleBand({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    final s = Socle(context);
    return Container(
      height: 52,
      width: double.infinity,
      padding: const EdgeInsets.only(left: 88),
      alignment: Alignment.centerLeft,
      decoration: BoxDecoration(
          color: s.side, border: Border(bottom: BorderSide(color: s.line))),
      child: Text.rich(TextSpan(
        style: TextStyle(
            fontSize: 17, fontWeight: FontWeight.bold, color: s.strong),
        children: [
          TextSpan(text: 'm', style: TextStyle(color: s.brand)),
          const TextSpan(text: 'REMOTE'),
        ],
      )),
    );
  }
}
