import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

interface Props {
    text: string;
    isOwn: boolean;
}

export const MessageBubble = ({ text, isOwn }: Props) => {
    return (
        <View style={[styles.bubble, isOwn ? styles.own : styles.peer]} selectable={false}>
            <Text style={styles.text}>{text}</Text>
        </View>
    );
};

const styles = StyleSheet.create({
    bubble: { padding: 12, borderRadius: 16, maxWidth: '80%', marginVertical: 4 },
    own: { backgroundColor: '#007AFF', alignSelf: 'flex-end' },
    peer: { backgroundColor: '#333', alignSelf: 'flex-start' },
    text: { color: 'white', fontSize: 16 }
});
// SECURITY: selectable={false} prevents text copy-pasting.
