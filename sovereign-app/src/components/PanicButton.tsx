import React from 'react';
import { View, Text, TouchableOpacity, StyleSheet, Vibration } from 'react-native';
import { CryptoService } from '../services/CryptoService';

export const PanicButton = () => {
    const handleLongPress = async () => {
        // Haptic feedback to confirm initiation
        Vibration.vibrate([0, 500, 200, 500]);
        
        // SECURITY: Triggers immediate wipe without dismissible alerts
        await CryptoService.triggerPanicWipe();
    };

    return (
        <TouchableOpacity onLongPress={handleLongPress} delayLongPress={1500} style={styles.button}>
            <Text style={styles.text}>PANIC WIPE</Text>
        </TouchableOpacity>
    );
};

const styles = StyleSheet.create({
    button: { padding: 10, backgroundColor: 'red', borderRadius: 5 },
    text: { color: 'white', fontWeight: 'bold' }
});
