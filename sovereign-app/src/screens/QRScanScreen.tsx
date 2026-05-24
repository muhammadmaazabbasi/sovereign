import React, { useState } from 'react';
import { View, Text, TextInput, TouchableOpacity, StyleSheet, Alert, ScrollView, KeyboardAvoidingView, Platform } from 'react-native';
import { StackNavigationProp } from '@react-navigation/stack';
import { RootStackParamList } from '../App';
import { contactStore } from '../utils/contactStore';

type QRScanNavProp = StackNavigationProp<RootStackParamList, 'QRScan'>;

interface Props {
    navigation: QRScanNavProp;
}

export const QRScanScreen: React.FC<Props> = ({ navigation }) => {
    const [nameInput, setNameInput] = useState('');
    const [idInput, setIdInput] = useState('');

    const handleConfirm = async () => {
        if (!nameInput.trim()) {
            Alert.alert('Name required', 'Please give this contact a name.');
            return;
        }
        try {
            const parsed = JSON.parse(idInput.trim());
            if (!parsed.handle || !parsed.key_bundle) throw new Error('Missing fields');

            await contactStore.add({
                id: Date.now().toString(),
                name: nameInput.trim(),
                handle: parsed.handle,
                keyBundle: parsed.key_bundle,
            });

            Alert.alert(
                '✓ Contact Added',
                `${nameInput.trim()} has been added to your contacts.`,
                [{ text: 'OK', onPress: () => navigation.navigate('Contacts') }],
            );
        } catch {
            Alert.alert(
                'Invalid Identity',
                'This does not look like a valid Sovereign identity string. Ask your contact to copy it from their "Your Identity" screen.',
            );
        }
    };

    return (
        <KeyboardAvoidingView style={{ flex: 1 }} behavior={Platform.OS === 'ios' ? 'padding' : undefined}>
            <ScrollView contentContainerStyle={styles.container}>
                <View style={styles.headerBox}>
                    <Text style={styles.headerIcon}>📋</Text>
                    <Text style={styles.headerNote}>
                        MANUAL ENTRY MODE{'\n'}
                        Paste the contact's identity string below.
                    </Text>
                </View>

                <Text style={styles.sectionLabel}>CONTACT NAME</Text>
                <TextInput
                    style={styles.input}
                    value={nameInput}
                    onChangeText={setNameInput}
                    placeholder="e.g. Alice"
                    placeholderTextColor="#555577"
                    autoFocus
                />

                <Text style={styles.sectionLabel}>PASTE IDENTITY STRING</Text>
                <TextInput
                    style={[styles.input, styles.textArea]}
                    value={idInput}
                    onChangeText={setIdInput}
                    placeholder={'{"handle":"SOV-...","key_bundle":"..."}'}
                    placeholderTextColor="#555577"
                    multiline
                    numberOfLines={5}
                />

                <TouchableOpacity style={styles.confirmButton} onPress={handleConfirm}>
                    <Text style={styles.confirmText}>Add Contact</Text>
                </TouchableOpacity>

                <TouchableOpacity style={styles.cancelButton} onPress={() => navigation.goBack()}>
                    <Text style={styles.cancelText}>Cancel</Text>
                </TouchableOpacity>
            </ScrollView>
        </KeyboardAvoidingView>
    );
};

const styles = StyleSheet.create({
    container: { flexGrow: 1, backgroundColor: '#050510', padding: 24, paddingTop: 32 },
    headerBox: { width: '100%', height: 120, backgroundColor: '#0d0d2b', borderRadius: 16, borderWidth: 1, borderColor: '#5b4cff44', justifyContent: 'center', alignItems: 'center', marginBottom: 32 },
    headerIcon: { fontSize: 36, marginBottom: 8 },
    headerNote: { color: '#8888cc', fontSize: 13, textAlign: 'center', lineHeight: 20, fontWeight: '600' },
    sectionLabel: { color: '#5b4cff', fontSize: 10, fontWeight: '900', letterSpacing: 3, marginBottom: 8 },
    input: { backgroundColor: '#0d0d2b', borderRadius: 12, borderWidth: 1, borderColor: '#333366', color: '#fff', fontSize: 14, paddingHorizontal: 16, paddingVertical: 12, marginBottom: 24 },
    textArea: { height: 120, textAlignVertical: 'top', fontFamily: 'monospace', fontSize: 12 },
    confirmButton: { backgroundColor: '#5b4cff', borderRadius: 28, paddingVertical: 16, alignItems: 'center', marginBottom: 12 },
    confirmText: { color: '#fff', fontSize: 16, fontWeight: 'bold' },
    cancelButton: { paddingVertical: 12, alignItems: 'center' },
    cancelText: { color: '#666688', fontSize: 15 },
});
