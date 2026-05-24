/**
 * QRDisplayScreen — Shows the user's own identity so they can share it with contacts.
 *
 * Displays the identity as a selectable, copyable string.
 * The user can long-press to select and copy it via the OS copy menu.
 */
import React, { useState } from 'react';
import {
    View,
    Text,
    TouchableOpacity,
    StyleSheet,
    Alert,
    ScrollView,
} from 'react-native';
import { StackNavigationProp } from '@react-navigation/stack';
import { RouteProp } from '@react-navigation/native';
import { RootStackParamList } from '../App';

type QRDisplayNavProp = StackNavigationProp<RootStackParamList, 'QRDisplay'>;
type QRDisplayRouteProp = RouteProp<RootStackParamList, 'QRDisplay'>;

interface Props {
    navigation: QRDisplayNavProp;
    route: QRDisplayRouteProp;
}

export const QRDisplayScreen: React.FC<Props> = ({ navigation, route }) => {
    const { handle, keyBundle } = route.params;

    // The shareable identity string a contact will paste
    const identityString = JSON.stringify({ handle, key_bundle: keyBundle });

    const handleCopyHint = () => {
        Alert.alert(
            'How to Copy',
            'Long-press the identity string below to select it, then tap "Copy" from the popup menu. Share it with your contact via any channel.',
        );
    };

    const handleAddContact = () => {
        navigation.navigate('QRScan');
    };

    const handleSkipToContacts = () => {
        navigation.navigate('Contacts');
    };

    return (
        <ScrollView contentContainerStyle={styles.container}>
            <Text style={styles.sectionLabel}>YOUR SOVEREIGN IDENTITY</Text>
            <Text style={styles.sub}>
                Share the string below with a contact (in person or via a trusted channel).
                They paste it into their app to add you.
            </Text>

            {/* Visual identity panel */}
            <View style={styles.idPanel}>
                <Text style={styles.handleLabel}>HANDLE</Text>
                <Text style={styles.handleText} selectable={true}>{handle}</Text>

                <View style={styles.divider} />

                <Text style={styles.handleLabel}>PUBLIC KEY BUNDLE</Text>
                <Text style={styles.keyText} numberOfLines={4} ellipsizeMode="middle">
                    {keyBundle}
                </Text>
            </View>

            {/* Identity string — selectable for copy */}
            <View style={styles.copyPanel}>
                <Text style={styles.copyLabel}>IDENTITY STRING (long-press to select & copy)</Text>
                <Text style={styles.copyText} selectable={true}>
                    {identityString}
                </Text>
            </View>

            {/* Copy hint button */}
            <TouchableOpacity style={styles.copyButton} onPress={handleCopyHint}>
                <Text style={styles.copyButtonText}>📋 How to Copy</Text>
            </TouchableOpacity>

            <Text style={styles.warningLabel}>⚠ In-person exchange is most secure.</Text>

            <View style={styles.actionRow}>
                <TouchableOpacity style={styles.primaryButton} onPress={handleAddContact}>
                    <Text style={styles.primaryButtonText}>Add a Contact →</Text>
                </TouchableOpacity>
                <TouchableOpacity style={styles.secondaryButton} onPress={handleSkipToContacts}>
                    <Text style={styles.secondaryButtonText}>Go to Contacts</Text>
                </TouchableOpacity>
            </View>
        </ScrollView>
    );
};

const styles = StyleSheet.create({
    container: {
        flexGrow: 1,
        backgroundColor: '#050510',
        alignItems: 'center',
        padding: 24,
        paddingTop: 40,
    },
    sectionLabel: {
        color: '#5b4cff',
        fontSize: 13,
        fontWeight: '900',
        letterSpacing: 4,
        marginBottom: 8,
    },
    sub: {
        color: '#8888cc',
        fontSize: 14,
        textAlign: 'center',
        lineHeight: 22,
        marginBottom: 32,
    },
    idPanel: {
        width: '100%',
        backgroundColor: '#0d0d2b',
        borderRadius: 16,
        borderWidth: 1,
        borderColor: '#5b4cff44',
        padding: 20,
        marginBottom: 16,
    },
    handleLabel: {
        color: '#5b4cff',
        fontSize: 10,
        fontWeight: '700',
        letterSpacing: 3,
        marginBottom: 6,
    },
    handleText: {
        color: '#ffffff',
        fontSize: 18,
        fontWeight: 'bold',
        letterSpacing: 2,
        marginBottom: 16,
    },
    divider: {
        height: 1,
        backgroundColor: '#5b4cff22',
        marginBottom: 16,
    },
    keyText: {
        color: '#aaaaee',
        fontSize: 11,
        fontFamily: 'monospace',
        lineHeight: 18,
    },
    copyPanel: {
        width: '100%',
        backgroundColor: '#111133',
        borderRadius: 12,
        borderWidth: 1,
        borderColor: '#5b4cff33',
        padding: 14,
        marginBottom: 16,
    },
    copyLabel: {
        color: '#5b4cff',
        fontSize: 9,
        fontWeight: '700',
        letterSpacing: 2,
        marginBottom: 8,
    },
    copyText: {
        color: '#ccccff',
        fontSize: 10,
        fontFamily: 'monospace',
        lineHeight: 16,
    },
    copyButton: {
        backgroundColor: '#1a1a3a',
        borderWidth: 1,
        borderColor: '#5b4cff',
        borderRadius: 12,
        paddingVertical: 12,
        paddingHorizontal: 28,
        marginBottom: 16,
    },
    copyButtonText: {
        color: '#5b4cff',
        fontSize: 15,
        fontWeight: 'bold',
    },
    warningLabel: {
        color: '#ff9900',
        fontSize: 12,
        marginBottom: 36,
        textAlign: 'center',
    },
    actionRow: {
        width: '100%',
        gap: 12,
    },
    primaryButton: {
        backgroundColor: '#5b4cff',
        borderRadius: 32,
        paddingVertical: 16,
        alignItems: 'center',
    },
    primaryButtonText: {
        color: '#fff',
        fontSize: 16,
        fontWeight: 'bold',
        letterSpacing: 1,
    },
    secondaryButton: {
        borderWidth: 1,
        borderColor: '#333366',
        borderRadius: 32,
        paddingVertical: 14,
        alignItems: 'center',
    },
    secondaryButtonText: {
        color: '#8888cc',
        fontSize: 15,
    },
});
