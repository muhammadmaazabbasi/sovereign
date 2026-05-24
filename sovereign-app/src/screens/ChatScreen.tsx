import React, { useState } from 'react';
import { View, TextInput, FlatList, TouchableOpacity, Text, StyleSheet, KeyboardAvoidingView, Platform, Alert } from 'react-native';
import { RouteProp } from '@react-navigation/native';
import { RootStackParamList } from '../App';

type ChatRouteProp = RouteProp<RootStackParamList, 'Chat'>;

interface ChatScreenProps {
    route?: ChatRouteProp;
}

interface ChatMessage {
    id: string;
    text: string;
    isSent: boolean;
}

export const ChatScreen: React.FC<ChatScreenProps> = ({ route }) => {
    const contactName = route?.params?.contactName ?? 'Chat';
    const sessionId = route?.params?.sessionId ?? 'unknown';
    const [message, setMessage] = useState('');
    const [messages, setMessages] = useState<ChatMessage[]>([]);

    const handleSend = () => {
        if (!message.trim()) return;
        const trimmed = message.trim();
        setMessage('');

        // Add to local display
        setMessages(prev => [...prev, {
            id: `sent-${Date.now()}`,
            text: trimmed,
            isSent: true,
        }]);

        // Async send — fully isolated, cannot crash the app
        (async () => {
            try {
                const { CryptoService } = require('../services/CryptoService');
                const { contactStore } = require('../utils/contactStore');
                const contact = contactStore.getByHandle(sessionId);
                const keyBundle = contact ? contact.keyBundle : undefined;
                const result = await CryptoService.encryptAndSend(sessionId, trimmed, keyBundle);
                if (result && result.error) {
                    console.warn('Send warning:', result.error);
                }
            } catch (e) {
                console.error('handleSend async error:', e);
                // silently fail — message shown locally regardless
            }
        })();
    };

    // Poll for messages — fully isolated
    React.useEffect(() => {
        let active = true;
        const doPoll = async () => {
            try {
                const { CryptoService } = require('../services/CryptoService');
                const { identityStore } = require('../utils/identityStore');
                const myId = await identityStore.get();
                if (!myId || !active) return;
                const texts = await CryptoService.fetchAndDecryptAll(myId.handle);
                if (!active || !texts || !Array.isArray(texts) || texts.length === 0) return;
                setMessages(prev => {
                    const newMsgs = [...prev];
                    for (const t of texts) {
                        if (typeof t === 'string' && t.length > 0) {
                            newMsgs.push({
                                id: `recv-${Date.now()}-${Math.random()}`,
                                text: t,
                                isSent: false,
                            });
                        }
                    }
                    return newMsgs;
                });
            } catch (e) {
                console.error('doPoll error:', e);
                // ignore all errors — never crash
            }
        };

        const timer = setInterval(() => { doPoll().catch(() => {}); }, 5000);
        // First poll after 2s
        const first = setTimeout(() => { doPoll().catch(() => {}); }, 2000);

        return () => { active = false; clearInterval(timer); clearTimeout(first); };
    }, [sessionId]);

    return (
        <KeyboardAvoidingView
            style={styles.container}
            behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
        >
            <View style={styles.header}>
                <Text style={styles.headerTitle}>{contactName}</Text>
                <Text style={styles.headerSub}>{sessionId.substring(0, 20)}...</Text>
            </View>

            <FlatList
                data={messages}
                keyExtractor={(item) => item.id}
                style={styles.messageList}
                renderItem={({ item }) => (
                    <View style={[styles.bubble, item.isSent ? styles.sent : styles.received]}>
                        <Text style={styles.bubbleText}>{item.text}</Text>
                    </View>
                )}
                ListEmptyComponent={
                    <View style={styles.emptyChat}>
                        <Text style={styles.emptyIcon}>💬</Text>
                        <Text style={styles.emptyText}>No messages yet</Text>
                    </View>
                }
            />

            <View style={styles.inputRow}>
                <TextInput
                    style={styles.input}
                    value={message}
                    onChangeText={setMessage}
                    placeholder="Type a message..."
                    placeholderTextColor="#555"
                    returnKeyType="send"
                    onSubmitEditing={handleSend}
                />
                <TouchableOpacity style={styles.sendBtn} onPress={handleSend}>
                    <Text style={styles.sendText}>Send</Text>
                </TouchableOpacity>
            </View>
        </KeyboardAvoidingView>
    );
};

const styles = StyleSheet.create({
    container: { flex: 1, backgroundColor: '#050510' },
    header: { padding: 14, borderBottomWidth: 1, borderBottomColor: '#1a1a3a', backgroundColor: '#0a0a1a' },
    headerTitle: { color: '#fff', fontSize: 16, fontWeight: 'bold' },
    headerSub: { color: '#5b4cff', fontSize: 10, fontFamily: 'monospace', marginTop: 2 },
    messageList: { flex: 1, padding: 12 },
    bubble: { borderRadius: 16, padding: 10, marginVertical: 3, maxWidth: '78%' },
    sent: { backgroundColor: '#5b4cff', alignSelf: 'flex-end', borderBottomRightRadius: 4 },
    received: { backgroundColor: '#1a1a2e', alignSelf: 'flex-start', borderBottomLeftRadius: 4 },
    bubbleText: { color: '#fff', fontSize: 15 },
    emptyChat: { alignItems: 'center', paddingTop: 80 },
    emptyIcon: { fontSize: 40, marginBottom: 8 },
    emptyText: { color: '#555577', fontSize: 14 },
    inputRow: { flexDirection: 'row', padding: 10, borderTopWidth: 1, borderTopColor: '#1a1a3a', backgroundColor: '#0a0a1a', alignItems: 'center' },
    input: { flex: 1, height: 44, backgroundColor: '#111', borderRadius: 22, paddingHorizontal: 16, color: '#fff', fontSize: 15, borderWidth: 1, borderColor: '#2a2a4a' },
    sendBtn: { marginLeft: 10, backgroundColor: '#5b4cff', borderRadius: 22, paddingHorizontal: 20, paddingVertical: 10 },
    sendText: { color: '#fff', fontWeight: 'bold', fontSize: 15 },
});
