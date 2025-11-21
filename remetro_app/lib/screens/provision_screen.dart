import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/ble_service.dart';

class ProvisionScreen extends StatefulWidget {
  const ProvisionScreen({super.key});

  @override
  State<ProvisionScreen> createState() => _ProvisionScreenState();
}

class _ProvisionScreenState extends State<ProvisionScreen> {
  final _formKey = GlobalKey<FormState>();
  final _ssidController = TextEditingController();
  final _passwordController = TextEditingController();
  final _stationController = TextEditingController();
  bool _obscurePassword = true;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Configure reMetro'),
        backgroundColor: Colors.orange,
      ),
      body: Consumer<BleService>(
        builder: (context, bleService, child) {
          return SingleChildScrollView(
            padding: const EdgeInsets.all(16),
            child: Form(
              key: _formKey,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  // Connected device info
                  Card(
                    child: Padding(
                      padding: const EdgeInsets.all(16),
                      child: Row(
                        children: [
                          const Icon(
                            Icons.bluetooth_connected,
                            color: Colors.green,
                            size: 32,
                          ),
                          const SizedBox(width: 16),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                const Text(
                                  'Connected to:',
                                  style: TextStyle(
                                    fontSize: 12,
                                    color: Colors.grey,
                                  ),
                                ),
                                Text(
                                  bleService.connectedDevice?.platformName ??
                                      'Unknown',
                                  style: const TextStyle(
                                    fontSize: 18,
                                    fontWeight: FontWeight.bold,
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),

                  const SizedBox(height: 24),

                  // WiFi SSID
                  TextFormField(
                    controller: _ssidController,
                    decoration: const InputDecoration(
                      labelText: 'WiFi Network Name (SSID)',
                      border: OutlineInputBorder(),
                      prefixIcon: Icon(Icons.wifi),
                    ),
                    validator: (value) {
                      if (value == null || value.isEmpty) {
                        return 'Please enter WiFi network name';
                      }
                      if (value.length > 32) {
                        return 'SSID too long (max 32 characters)';
                      }
                      return null;
                    },
                  ),

                  const SizedBox(height: 16),

                  // WiFi Password
                  TextFormField(
                    controller: _passwordController,
                    obscureText: _obscurePassword,
                    decoration: InputDecoration(
                      labelText: 'WiFi Password',
                      border: const OutlineInputBorder(),
                      prefixIcon: const Icon(Icons.lock),
                      suffixIcon: IconButton(
                        icon: Icon(
                          _obscurePassword
                              ? Icons.visibility
                              : Icons.visibility_off,
                        ),
                        onPressed: () {
                          setState(() {
                            _obscurePassword = !_obscurePassword;
                          });
                        },
                      ),
                    ),
                    validator: (value) {
                      if (value == null || value.isEmpty) {
                        return 'Please enter WiFi password';
                      }
                      if (value.length > 64) {
                        return 'Password too long (max 64 characters)';
                      }
                      return null;
                    },
                  ),

                  const SizedBox(height: 16),

                  // Station Code
                  TextFormField(
                    controller: _stationController,
                    decoration: const InputDecoration(
                      labelText: 'Metro Station Code (e.g., A01, K01)',
                      border: OutlineInputBorder(),
                      prefixIcon: Icon(Icons.subway),
                      hintText: 'A01',
                    ),
                    textCapitalization: TextCapitalization.characters,
                    validator: (value) {
                      if (value == null || value.isEmpty) {
                        return 'Please enter station code';
                      }
                      if (value.length > 8) {
                        return 'Station code too long';
                      }
                      return null;
                    },
                  ),

                  const SizedBox(height: 24),

                  // Status message
                  if (bleService.statusMessage.isNotEmpty)
                    Container(
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: _getStatusColor(bleService.status)
                            .withOpacity(0.1),
                        borderRadius: BorderRadius.circular(8),
                        border: Border.all(
                          color: _getStatusColor(bleService.status),
                        ),
                      ),
                      child: Row(
                        children: [
                          Icon(
                            _getStatusIcon(bleService.status),
                            color: _getStatusColor(bleService.status),
                          ),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Text(
                              bleService.statusMessage,
                              style: TextStyle(
                                color: _getStatusColor(bleService.status),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),

                  const SizedBox(height: 24),

                  // Provision button
                  ElevatedButton(
                    onPressed: bleService.status ==
                            ProvisioningStatus.provisioning
                        ? null
                        : _onProvisionPressed,
                    style: ElevatedButton.styleFrom(
                      backgroundColor: Colors.orange,
                      foregroundColor: Colors.white,
                      minimumSize: const Size(double.infinity, 56),
                    ),
                    child: bleService.status == ProvisioningStatus.provisioning
                        ? const SizedBox(
                            height: 20,
                            width: 20,
                            child: CircularProgressIndicator(
                              strokeWidth: 2,
                              valueColor:
                                  AlwaysStoppedAnimation<Color>(Colors.white),
                            ),
                          )
                        : const Text(
                            'Configure Device',
                            style: TextStyle(fontSize: 18),
                          ),
                  ),

                  const SizedBox(height: 16),

                  // Info text
                  const Card(
                    color: Colors.blue,
                    child: Padding(
                      padding: EdgeInsets.all(16),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Icon(Icons.info_outline, color: Colors.white),
                              SizedBox(width: 8),
                              Text(
                                'What happens next?',
                                style: TextStyle(
                                  color: Colors.white,
                                  fontWeight: FontWeight.bold,
                                ),
                              ),
                            ],
                          ),
                          SizedBox(height: 8),
                          Text(
                            '1. Your reMetro will connect to WiFi\n'
                            '2. It will fetch live train data for your station\n'
                            '3. The display will show real-time arrivals',
                            style: TextStyle(color: Colors.white),
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
  }

  void _onProvisionPressed() async {
    if (_formKey.currentState!.validate()) {
      final bleService = context.read<BleService>();

      await bleService.provision(
        ssid: _ssidController.text,
        password: _passwordController.text,
        stationCode: _stationController.text.toUpperCase(),
      );

      if (bleService.status == ProvisioningStatus.success) {
        if (mounted) {
          // Show success dialog
          showDialog(
            context: context,
            barrierDismissible: false,
            builder: (context) => AlertDialog(
              title: const Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green),
                  SizedBox(width: 8),
                  Text('Success!'),
                ],
              ),
              content: const Text(
                'Your reMetro has been configured successfully!\n\n'
                'The device will now connect to WiFi and start displaying '
                'real-time train arrivals.',
              ),
              actions: [
                TextButton(
                  onPressed: () {
                    Navigator.of(context).popUntil((route) => route.isFirst);
                  },
                  child: const Text('Done'),
                ),
              ],
            ),
          );
        }
      }
    }
  }

  Color _getStatusColor(ProvisioningStatus status) {
    switch (status) {
      case ProvisioningStatus.success:
        return Colors.green;
      case ProvisioningStatus.failed:
        return Colors.red;
      case ProvisioningStatus.provisioning:
        return Colors.blue;
      default:
        return Colors.orange;
    }
  }

  IconData _getStatusIcon(ProvisioningStatus status) {
    switch (status) {
      case ProvisioningStatus.success:
        return Icons.check_circle;
      case ProvisioningStatus.failed:
        return Icons.error;
      case ProvisioningStatus.provisioning:
        return Icons.hourglass_empty;
      default:
        return Icons.info;
    }
  }

  @override
  void dispose() {
    _ssidController.dispose();
    _passwordController.dispose();
    _stationController.dispose();
    super.dispose();
  }
}
