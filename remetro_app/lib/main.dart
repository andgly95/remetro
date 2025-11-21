import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'screens/scan_screen.dart';
import 'services/ble_service.dart';

void main() {
  runApp(const ReMetroApp());
}

class ReMetroApp extends StatelessWidget {
  const ReMetroApp({super.key});

  @override
  Widget build(BuildContext context) {
    return ChangeNotifierProvider(
      create: (_) => BleService(),
      child: MaterialApp(
        title: 'reMetro Setup',
        theme: ThemeData(
          primarySwatch: Colors.orange,
          useMaterial3: true,
        ),
        home: const ScanScreen(),
      ),
    );
  }
}
