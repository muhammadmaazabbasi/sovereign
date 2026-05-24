/**
 * SOVEREIGN — Root Application Component
 *
 * Full navigation stack:
 *   Onboarding → QRDisplay (show own identity) → Contacts (list + add)
 *   Contacts → QRScan (scan a peer) → Contacts
 *   Contacts → Chat (with selected contact)
 */
import React from 'react';
import { NavigationContainer } from '@react-navigation/native';
import { createStackNavigator } from '@react-navigation/stack';

import { OnboardingScreen } from './screens/OnboardingScreen';
import { QRDisplayScreen } from './screens/QRDisplayScreen';
import { QRScanScreen } from './screens/QRScanScreen';
import { ContactsScreen } from './screens/ContactsScreen';
import { ChatScreen } from './screens/ChatScreen';

import { identityStore } from './utils/identityStore';
import { contactStore } from './utils/contactStore';
import { View, ActivityIndicator } from 'react-native';

export type RootStackParamList = {
    Onboarding: undefined;
    QRDisplay: { handle: string; keyBundle: string };
    QRScan: undefined;
    Contacts: undefined;
    Chat: { sessionId: string; contactName: string };
};

const Stack = createStackNavigator<RootStackParamList>();

const App: React.FC = () => {
    const [isReady, setIsReady] = React.useState(false);
    const [hasIdentity, setHasIdentity] = React.useState(false);

    React.useEffect(() => {
        const init = async () => {
            await contactStore.initialize();
            const id = await identityStore.get();
            if (id) {
                setHasIdentity(true);
            }
            setIsReady(true);
        };
        init();
    }, []);

    if (!isReady) {
        return (
            <View style={{ flex: 1, backgroundColor: '#050510', justifyContent: 'center', alignItems: 'center' }}>
                <ActivityIndicator size="large" color="#5b4cff" />
            </View>
        );
    }

    return (
        <NavigationContainer>
            <Stack.Navigator
                initialRouteName={hasIdentity ? "Contacts" : "Onboarding"}
                screenOptions={{
                    headerStyle: { backgroundColor: '#050510' },
                    headerTintColor: '#5b4cff',
                    headerTitleStyle: { fontWeight: '900', letterSpacing: 4 },
                    cardStyle: { backgroundColor: '#050510' },
                }}
            >
                <Stack.Screen
                    name="Onboarding"
                    component={OnboardingScreen}
                    options={{ headerShown: false }}
                />
                <Stack.Screen
                    name="QRDisplay"
                    component={QRDisplayScreen}
                    options={{ title: 'YOUR IDENTITY' }}
                />
                <Stack.Screen
                    name="QRScan"
                    component={QRScanScreen}
                    options={{ title: 'ADD CONTACT' }}
                />
                <Stack.Screen
                    name="Contacts"
                    component={ContactsScreen}
                    options={{ title: 'CONTACTS', headerLeft: () => null }}
                />
                <Stack.Screen
                    name="Chat"
                    component={ChatScreen}
                    options={({ route }) => ({ title: (route.params as any)?.contactName ?? 'CHAT' })}
                />
            </Stack.Navigator>
        </NavigationContainer>
    );
};

export default App;
