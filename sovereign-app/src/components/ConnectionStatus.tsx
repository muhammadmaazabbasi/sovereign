import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { RelayService } from '../services/RelayService';

export const ConnectionStatus = () => {
    const [status, setStatus] = useState<'Connected' | 'Offline'>('Offline');

    useEffect(() => {
        const check = async () => {
            const ok = await RelayService.isReachable();
            setStatus(ok ? 'Connected' : 'Offline');
        };
        check();
        const interval = setInterval(check, 10000);
        return () => clearInterval(interval);
    }, []);

    const color = status === 'Connected' ? '#00ff88' : '#ff4444';

    return (
        <View style={styles.container}>
            <View style={[styles.indicator, { backgroundColor: color }]} />
            <Text style={[styles.text, { color }]}>{status}</Text>
        </View>
    );
};

const styles = StyleSheet.create({
    container: { flexDirection: 'row', alignItems: 'center', padding: 5 },
    indicator: { width: 8, height: 8, borderRadius: 4, marginRight: 6 },
    text: { fontSize: 11, fontWeight: '700', letterSpacing: 1 }
});
// SECURITY: IP addresses and circuit details are never shown.
