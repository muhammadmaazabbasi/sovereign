/**
 * ContactsScreen — Full contact management: add, remove, view, open chat.
 *
 * Contacts are persisted via AsyncStorage. Each contact has a name, handle, and key bundle.
 * Tapping a contact opens the ChatScreen with that contact's sessionId.
 * Long-pressing a contact shows a delete confirmation.
 */
import React, { useState, useCallback } from 'react';
import {
    View,
    Text,
    FlatList,
    TouchableOpacity,
    TextInput,
    Modal,
    StyleSheet,
    Alert,
    KeyboardAvoidingView,
    Platform,
} from 'react-native';
import { StackNavigationProp } from '@react-navigation/stack';
import { useFocusEffect } from '@react-navigation/native';
import { RootStackParamList } from '../App';
import { contactStore, Contact } from '../utils/contactStore';
import { identityStore } from '../utils/identityStore';
import { RelayService } from '../services/RelayService';

type ContactsNavProp = StackNavigationProp<RootStackParamList, 'Contacts'>;

interface Props {
    navigation: ContactsNavProp;
}

export const ContactsScreen: React.FC<Props> = ({ navigation }) => {
    const [contacts, setContacts] = useState<Contact[]>([]);
    const [modalVisible, setModalVisible] = useState(false);
    const [pasteInput, setPasteInput] = useState('');
    const [nameInput, setNameInput] = useState('');
    const [relayStatus, setRelayStatus] = useState<'checking' | 'online' | 'offline'>('checking');

    // Refresh contact list every time this screen comes into focus
    useFocusEffect(
        useCallback(() => {
            setContacts(contactStore.getAll());
            // Check relay health
            RelayService.isReachable().then(ok => setRelayStatus(ok ? 'online' : 'offline'));
        }, []),
    );

    const handleOpenChat = (contact: Contact) => {
        navigation.navigate('Chat', {
            sessionId: contact.handle,
            contactName: contact.name,
        });
    };

    const handleDeleteContact = (contact: Contact) => {
        Alert.alert(
            'Delete Contact',
            `Are you sure you want to remove "${contact.name}"?`,
            [
                { text: 'Cancel', style: 'cancel' },
                {
                    text: 'Delete',
                    style: 'destructive',
                    onPress: async () => {
                        await contactStore.remove(contact.id);
                        setContacts(contactStore.getAll());
                    },
                },
            ],
        );
    };

    const handleAddFromPaste = async () => {
        if (!nameInput.trim()) {
            Alert.alert('Name required', 'Please enter a name for this contact.');
            return;
        }
        try {
            const parsed = JSON.parse(pasteInput.trim());
            if (!parsed.handle || !parsed.key_bundle) throw new Error('Invalid identity string');
            await contactStore.add({
                id: Date.now().toString(),
                name: nameInput.trim(),
                handle: parsed.handle,
                keyBundle: parsed.key_bundle,
            });
            setContacts(contactStore.getAll());
            setModalVisible(false);
            setPasteInput('');
            setNameInput('');
            Alert.alert('✓ Contact Added', `${nameInput.trim()} has been added.`);
        } catch {
            Alert.alert('Invalid Identity', 'The pasted string is not a valid Sovereign identity. Ask your contact to copy it from their "Your Identity" screen.');
        }
    };

    const renderContact = ({ item }: { item: Contact }) => (
        <TouchableOpacity
            style={styles.contactRow}
            onPress={() => handleOpenChat(item)}
            onLongPress={() => handleDeleteContact(item)}
        >
            <View style={styles.avatar}>
                <Text style={styles.avatarText}>{item.name.charAt(0).toUpperCase()}</Text>
            </View>
            <View style={styles.contactInfo}>
                <Text style={styles.contactName}>{item.name}</Text>
                <Text style={styles.contactHandle} numberOfLines={1} ellipsizeMode="middle">
                    {item.handle}
                </Text>
            </View>
            <Text style={styles.chevron}>›</Text>
        </TouchableOpacity>
    );

    const statusColor = relayStatus === 'online' ? '#00ff88' : relayStatus === 'offline' ? '#ff4444' : '#ffaa00';
    const statusText = relayStatus === 'online' ? 'Relay Online' : relayStatus === 'offline' ? 'Relay Offline' : 'Checking...';

    return (
        <View style={styles.container}>
            {/* Relay status bar */}
            <View style={styles.statusBar}>
                <View style={[styles.statusDot, { backgroundColor: statusColor }]} />
                <Text style={[styles.statusText, { color: statusColor }]}>{statusText}</Text>
            </View>

            <TouchableOpacity
                style={styles.identityBar}
                onPress={async () => {
                    const id = await identityStore.get();
                    if (id) {
                        navigation.navigate('QRDisplay', { handle: id.handle, keyBundle: id.keyBundle });
                    }
                }}
            >
                <Text style={styles.identityBarText}>View Your Identity</Text>
                <Text style={styles.identityBarArrow}>→</Text>
            </TouchableOpacity>

            {contacts.length === 0 ? (
                <View style={styles.emptyState}>
                    <Text style={styles.emptyIcon}>🔐</Text>
                    <Text style={styles.emptyTitle}>No Contacts Yet</Text>
                    <Text style={styles.emptySubtitle}>
                        Tap "Add Contact" below to paste a contact's identity string.
                    </Text>
                </View>
            ) : (
                <FlatList
                    data={contacts}
                    keyExtractor={(c) => c.id}
                    renderItem={renderContact}
                    contentContainerStyle={styles.list}
                />
            )}

            {/* Hint text */}
            {contacts.length > 0 && (
                <Text style={styles.hintText}>Long press a contact to delete</Text>
            )}

            {/* FAB — add contact */}
            <View style={styles.fabRow}>
                <TouchableOpacity
                    style={styles.fabPaste}
                    onPress={() => setModalVisible(true)}
                >
                    <Text style={styles.fabText}>+ Add Contact</Text>
                </TouchableOpacity>
            </View>

            {/* Paste-Identity Modal */}
            <Modal visible={modalVisible} animationType="slide" transparent>
                <KeyboardAvoidingView
                    style={styles.modalOverlay}
                    behavior={Platform.OS === 'ios' ? 'padding' : undefined}
                >
                    <View style={styles.modalSheet}>
                        <Text style={styles.modalTitle}>ADD CONTACT</Text>
                        <Text style={styles.modalLabel}>Contact Name</Text>
                        <TextInput
                            style={styles.modalInput}
                            value={nameInput}
                            onChangeText={setNameInput}
                            placeholder="e.g. Alice"
                            placeholderTextColor="#555577"
                            autoFocus
                        />
                        <Text style={styles.modalLabel}>Paste Identity String</Text>
                        <TextInput
                            style={[styles.modalInput, styles.modalTextArea]}
                            value={pasteInput}
                            onChangeText={setPasteInput}
                            placeholder={'{"handle":"SOV-...","key_bundle":"..."}'}
                            placeholderTextColor="#555577"
                            multiline
                            numberOfLines={4}
                        />
                        <TouchableOpacity style={styles.confirmButton} onPress={handleAddFromPaste}>
                            <Text style={styles.confirmButtonText}>Add Contact</Text>
                        </TouchableOpacity>
                        <TouchableOpacity
                            style={styles.cancelButton}
                            onPress={() => { setModalVisible(false); setPasteInput(''); setNameInput(''); }}
                        >
                            <Text style={styles.cancelButtonText}>Cancel</Text>
                        </TouchableOpacity>
                    </View>
                </KeyboardAvoidingView>
            </Modal>
        </View>
    );
};

const styles = StyleSheet.create({
    container: { flex: 1, backgroundColor: '#050510' },
    statusBar: {
        flexDirection: 'row',
        alignItems: 'center',
        justifyContent: 'center',
        paddingVertical: 8,
        backgroundColor: '#0a0a1a',
        borderBottomWidth: 1,
        borderBottomColor: '#111133',
    },
    statusDot: { width: 8, height: 8, borderRadius: 4, marginRight: 8 },
    statusText: { fontSize: 11, fontWeight: '700', letterSpacing: 1 },
    identityBar: {
        flexDirection: 'row',
        alignItems: 'center',
        justifyContent: 'space-between',
        backgroundColor: '#1a1a3a',
        paddingVertical: 12,
        paddingHorizontal: 20,
        margin: 16,
        marginBottom: 8,
        borderRadius: 12,
        borderWidth: 1,
        borderColor: '#5b4cff88',
    },
    identityBarText: { color: '#ffffff', fontSize: 13, fontWeight: '700', letterSpacing: 1 },
    identityBarArrow: { color: '#5b4cff', fontSize: 18, fontWeight: '900' },
    list: { padding: 16, paddingTop: 8 },
    emptyState: { flex: 1, justifyContent: 'center', alignItems: 'center', padding: 40 },
    emptyIcon: { fontSize: 56, marginBottom: 16 },
    emptyTitle: { color: '#ffffff', fontSize: 20, fontWeight: 'bold', marginBottom: 12 },
    emptySubtitle: { color: '#8888cc', fontSize: 14, textAlign: 'center', lineHeight: 22 },
    contactRow: {
        flexDirection: 'row',
        alignItems: 'center',
        backgroundColor: '#0d0d2b',
        borderRadius: 14,
        padding: 14,
        marginBottom: 10,
        borderWidth: 1,
        borderColor: '#5b4cff22',
    },
    avatar: {
        width: 44,
        height: 44,
        borderRadius: 22,
        backgroundColor: '#5b4cff',
        justifyContent: 'center',
        alignItems: 'center',
        marginRight: 14,
    },
    avatarText: { color: '#fff', fontSize: 18, fontWeight: 'bold' },
    contactInfo: { flex: 1 },
    contactName: { color: '#ffffff', fontSize: 16, fontWeight: '600', marginBottom: 2 },
    contactHandle: { color: '#5b4cff', fontSize: 11, fontFamily: 'monospace' },
    chevron: { color: '#5b4cff', fontSize: 22 },
    hintText: { color: '#444466', fontSize: 11, textAlign: 'center', paddingBottom: 4 },
    fabRow: {
        flexDirection: 'row',
        padding: 16,
        gap: 12,
        borderTopWidth: 1,
        borderTopColor: '#111133',
    },
    fabPaste: {
        flex: 1,
        backgroundColor: '#5b4cff',
        borderRadius: 28,
        paddingVertical: 14,
        alignItems: 'center',
    },
    fabText: { color: '#fff', fontSize: 15, fontWeight: 'bold' },
    modalOverlay: { flex: 1, justifyContent: 'flex-end', backgroundColor: '#000000aa' },
    modalSheet: {
        backgroundColor: '#0d0d2b',
        borderTopLeftRadius: 24,
        borderTopRightRadius: 24,
        padding: 28,
        paddingBottom: 40,
    },
    modalTitle: {
        color: '#5b4cff',
        fontSize: 13,
        fontWeight: '900',
        letterSpacing: 4,
        marginBottom: 24,
        textAlign: 'center',
    },
    modalLabel: { color: '#8888cc', fontSize: 12, fontWeight: '700', letterSpacing: 2, marginBottom: 8 },
    modalInput: {
        backgroundColor: '#050510',
        borderRadius: 12,
        borderWidth: 1,
        borderColor: '#333366',
        color: '#fff',
        fontSize: 14,
        paddingHorizontal: 14,
        paddingVertical: 10,
        marginBottom: 20,
    },
    modalTextArea: { height: 100, textAlignVertical: 'top' },
    confirmButton: {
        backgroundColor: '#5b4cff',
        borderRadius: 28,
        paddingVertical: 14,
        alignItems: 'center',
        marginBottom: 12,
    },
    confirmButtonText: { color: '#fff', fontSize: 16, fontWeight: 'bold' },
    cancelButton: { paddingVertical: 10, alignItems: 'center' },
    cancelButtonText: { color: '#666688', fontSize: 15 },
});
