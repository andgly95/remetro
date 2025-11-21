import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/ble_service.dart';
import 'provision_screen.dart';

class ScanScreen extends StatefulWidget {
  const ScanScreen({super.key});

  @override
  State<ScanScreen> createState() => _ScanScreenState();
}

class _ScanScreenState extends State<ScanScreen> {
  @override
  void initState() {
    super.initState();
    // Start scanning on launch
    WidgetsBinding.instance.addPostFrameCallback((_) {
      context.read<BleService>().startScan();
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('reMetro Setup'),
        backgroundColor: Colors.orange,
      ),
      body: Consumer<BleService>(
        builder: (context, bleService, child) {
          return Column(
            children: [
              // Status banner
              if (bleService.statusMessage.isNotEmpty)
                Container(
                  width: double.infinity,
                  padding: const EdgeInsets.all(16),
                  color: _getStatusColor(bleService.status),
                  child: Text(
                    bleService.statusMessage,
                    style: const TextStyle(color: Colors.white),
                    textAlign: TextAlign.center,
                  ),
                ),

              // Device list
              Expanded(
                child: bleService.discoveredDevices.isEmpty
                    ? Center(
                        child: Column(
                          mainAxisAlignment: MainAxisAlignment.center,
                          children: [
                            const CircularProgressIndicator(),
                            const SizedBox(height: 16),
                            Text(
                              bleService.status == ProvisioningStatus.scanning
                                  ? 'Searching for reMetro devices...'
                                  : 'No devices found',
                              style: Theme.of(context).textTheme.bodyLarge,
                            ),
                          ],
                        ),
                      )
                    : ListView.builder(
                        itemCount: bleService.discoveredDevices.length,
                        itemBuilder: (context, index) {
                          final device = bleService.discoveredDevices[index];
                          return ListTile(
                            leading: const Icon(
                              Icons.bluetooth,
                              color: Colors.orange,
                              size: 32,
                            ),
                            title: Text(
                              device.platformName,
                              style: const TextStyle(
                                fontWeight: FontWeight.bold,
                              ),
                            ),
                            subtitle: Text(device.remoteId.toString()),
                            trailing: const Icon(Icons.arrow_forward_ios),
                            onTap: () async {
                              await bleService.connect(device);
                              if (bleService.status ==
                                  ProvisioningStatus.connected) {
                                if (context.mounted) {
                                  Navigator.push(
                                    context,
                                    MaterialPageRoute(
                                      builder: (context) =>
                                          const ProvisionScreen(),
                                    ),
                                  );
                                }
                              }
                            },
                          );
                        },
                      ),
              ),

              // Rescan button
              Padding(
                padding: const EdgeInsets.all(16),
                child: ElevatedButton.icon(
                  onPressed: bleService.status == ProvisioningStatus.scanning
                      ? null
                      : () => bleService.startScan(),
                  icon: const Icon(Icons.refresh),
                  label: const Text('Rescan'),
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Colors.orange,
                    foregroundColor: Colors.white,
                    minimumSize: const Size(double.infinity, 48),
                  ),
                ),
              ),
            ],
          );
        },
      ),
    );
  }

  Color _getStatusColor(ProvisioningStatus status) {
    switch (status) {
      case ProvisioningStatus.success:
        return Colors.green;
      case ProvisioningStatus.failed:
        return Colors.red;
      case ProvisioningStatus.connecting:
      case ProvisioningStatus.provisioning:
        return Colors.blue;
      default:
        return Colors.orange;
    }
  }

  @override
  void dispose() {
    context.read<BleService>().stopScan();
    super.dispose();
  }
}
