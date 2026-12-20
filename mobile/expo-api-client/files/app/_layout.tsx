import { Stack } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import * as SplashScreen from 'expo-splash-screen';
import { useEffect } from 'react';
import { AuthProvider, useAuth } from '@/lib/auth';
import '../global.css';

// Prevent the splash screen from auto-hiding before we know if someone is signed in.
SplashScreen.preventAutoHideAsync();

function Screens() {
  const { signedIn } = useAuth();

  useEffect(() => {
    if (signedIn !== null) SplashScreen.hideAsync();
  }, [signedIn]);

  if (signedIn === null) return null;

  return (
    <Stack>
      <Stack.Protected guard={signedIn}>
        <Stack.Screen name="(tabs)" options={{ headerShown: false }} />
      </Stack.Protected>
      <Stack.Protected guard={!signedIn}>
        <Stack.Screen name="(auth)" options={{ headerShown: false }} />
      </Stack.Protected>
      <Stack.Screen name="+not-found" />
    </Stack>
  );
}

export default function RootLayout() {
  return (
    <AuthProvider>
      <Screens />
      <StatusBar style="auto" />
    </AuthProvider>
  );
}
