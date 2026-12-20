import { useCallback, useEffect, useMemo, useState } from 'react';
import { View, Text, TextInput, TouchableOpacity, FlatList } from 'react-native';
import { createItems, type Item } from '@/lib/items';
import { storage } from '@/lib/storage';

export default function HomeScreen() {
  const items = useMemo(() => createItems(storage), []);
  const [list, setList] = useState<Item[]>([]);
  const [text, setText] = useState('');
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setList(await items.list());
  }, [items]);

  useEffect(() => {
    let cancelled = false;
    items.list().then((all) => {
      if (!cancelled) setList(all);
    });
    return () => {
      cancelled = true;
    };
  }, [items]);

  async function onAdd() {
    try {
      await items.add(text);
      setText('');
      setError(null);
      await refresh();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Something went wrong');
    }
  }

  async function onRemove(id: string) {
    await items.remove(id);
    await refresh();
  }

  return (
    <View className="flex-1 bg-white p-6">
      <Text className="text-3xl font-bold text-gray-900 mb-2">My list</Text>
      <Text className="text-gray-600 mb-4">
        Everything you add here is saved on your phone. No account or internet needed.
      </Text>

      <View className="flex-row mb-2">
        <TextInput
          className="flex-1 border border-gray-300 rounded-lg px-3 py-2 mr-2"
          placeholder="Add something"
          value={text}
          onChangeText={setText}
          onSubmitEditing={onAdd}
        />
        <TouchableOpacity className="bg-blue-500 px-4 justify-center rounded-lg" onPress={onAdd}>
          <Text className="text-white font-semibold">Add</Text>
        </TouchableOpacity>
      </View>
      {error ? <Text className="text-red-600 mb-2">{error}</Text> : null}

      <FlatList
        data={list}
        keyExtractor={(item) => item.id}
        ListEmptyComponent={<Text className="text-gray-500 mt-4">Nothing yet. Add your first item above.</Text>}
        renderItem={({ item }) => (
          <View className="flex-row justify-between items-center py-3 border-b border-gray-100">
            <Text className="text-gray-900 flex-1">{item.text}</Text>
            <TouchableOpacity onPress={() => onRemove(item.id)}>
              <Text className="text-red-600">Delete</Text>
            </TouchableOpacity>
          </View>
        )}
      />
    </View>
  );
}
