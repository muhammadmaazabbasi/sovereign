import React, { useState } from 'react';
import { View, Text, TouchableOpacity, ActivityIndicator, StyleSheet, Alert } from 'react-native';
import { StackNavigationProp } from '@react-navigation/stack';
import { CryptoService } from '../services/CryptoService';
import { RootStackParamList } from '../App';
import { identityStore } from '../utils/identityStore';

type OnboardingNavProp = StackNavigationProp<RootStackParamList, 'Onboarding'>;

interface OnboardingScreenProps {
    navigation: OnboardingNavProp;
}

export const OnboardingScreen: React.FC<OnboardingScreenProps> = ({ navigation }) => {
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const handleGenerateIdentity = async () => {
        setLoading(true);
        setError(null);
        try {
            const bundle = await CryptoService.generateIdentity();
            if (bundle.error) {
                setError(bundle.error);
            } else {
                console.log('Identity generated:', bundle.handle);
                // Persist the identity so it doesn't change on restart
                await identityStore.save({
                    handle: bundle.handle,
                    keyBundle: bundle.key_bundle,
                });
                
                // Navigate to QR Display
                navigation.navigate('QRDisplay', {
                    handle: bundle.handle,
                    keyBundle: bundle.key_bundle,
                });
            }
        } catch (e: unknown) {
            const msg = e instanceof Error ? e.message : 'Unknown error';
            setError(msg);
            Alert.alert('Identity Error', msg);
        } finally {
            setLoading(false);
        }
    };

    return (
        <View style={styles.container}>
            <Text style={styles.title}>SOVEREIGN</Text>
            <Text style={styles.subtitle}>
                Quantum-resistant. Zero metadata.{'\n'}No phone number needed.
            </Text>

            {error ? (
                <Text style={styles.errorText}>{error}</Text>
            ) : null}

            {loading ? (
                <ActivityIndicator size="large" color="#5b4cff" style={styles.loader} />
            ) : (
                <TouchableOpacity style={styles.button} onPress={handleGenerateIdentity}>
                    <Text style={styles.buttonText}>Generate Identity</Text>
                </TouchableOpacity>
            )}

            <Text style={styles.note}>
                A cryptographic identity will be generated on this device.{'\n'}
                Your private keys never leave this phone.
            </Text>
        </View>
    );
};

const styles = StyleSheet.create({
    container: { flex: 1, justifyContent: 'center', alignItems: 'center', backgroundColor: '#050510', paddingHorizontal: 32 },
    title: { color: '#ffffff', fontSize: 36, fontWeight: '900', letterSpacing: 8, marginBottom: 16 },
    subtitle: { color: '#8888cc', fontSize: 16, textAlign: 'center', lineHeight: 24, marginBottom: 48 },
    loader: { marginVertical: 24 },
    button: { backgroundColor: '#5b4cff', paddingVertical: 16, paddingHorizontal: 48, borderRadius: 32, marginBottom: 24 },
    buttonText: { color: '#ffffff', fontSize: 18, fontWeight: 'bold', letterSpacing: 1 },
    errorText: { color: '#ff4444', marginBottom: 16, textAlign: 'center' },
    note: { color: '#444466', fontSize: 12, textAlign: 'center', lineHeight: 20, marginTop: 32 },
});

