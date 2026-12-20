import { useState } from 'react';
import { View, Text, TextInput, TouchableOpacity } from 'react-native';
import { Link } from 'expo-router';
import { useAuth } from '@/lib/auth';

export default function CreateAccountScreen() {
  const { createAccount } = useAuth();
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function onSubmit() {
    setBusy(true);
    setError(null);
    try {
      await createAccount(name.trim(), email.trim(), password);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Something went wrong. Please try again.');
      setBusy(false);
    }
  }

  return (
    <View className="flex-1 bg-white p-6 justify-center">
      <Text className="text-3xl font-bold text-gray-900 mb-6">Create your account</Text>
      <TextInput
        className="border border-gray-300 rounded-lg px-3 py-3 mb-3"
        placeholder="Your name"
        autoComplete="name"
        value={name}
        onChangeText={setName}
      />
      <TextInput
        className="border border-gray-300 rounded-lg px-3 py-3 mb-3"
        placeholder="Email"
        autoCapitalize="none"
        autoComplete="email"
        keyboardType="email-address"
        value={email}
        onChangeText={setEmail}
      />
      <TextInput
        className="border border-gray-300 rounded-lg px-3 py-3 mb-1"
        placeholder="Password"
        secureTextEntry
        autoComplete="new-password"
        value={password}
        onChangeText={setPassword}
        onSubmitEditing={onSubmit}
      />
      <Text className="text-gray-500 text-sm mb-3">At least 8 characters</Text>
      {error ? <Text className="text-red-600 mb-3">{error}</Text> : null}
      <TouchableOpacity
        className="bg-blue-500 py-3 rounded-lg items-center"
        onPress={onSubmit}
        disabled={busy}
      >
        <Text className="text-white font-semibold">{busy ? 'Creating…' : 'Create account'}</Text>
      </TouchableOpacity>
      <Link href="/sign-in" className="text-blue-500 text-center mt-6">
        Already have an account? Sign in
      </Link>
    </View>
  );
}
