// Temporary hxcpp compatibility override for Flight's portable Map.
//
// JavaScript's Map constructor accepts any iterable, including another Map. Flight's maintained
// implementation currently casts that input to Array<Dynamic>; hxcpp turns the non-array cast into
// null, and SWF timeline parsing crashes when it snapshots placements with `new Map(placements)`.
// `_Runtime.iterable` already handles both arrays and `_Map` safely on every non-JavaScript target.
package flighthq._internal;

@:keep
class _Map<K, V> {
  private final items:Array<{key:K, value:V}> = [];

  public var size(default, null):Int = 0;

  public function new(?source:Dynamic) {
    if (source != null) for (pair in _Runtime.iterable(source)) set(pair[0], pair[1]);
  }

  public function clear():Void {
    items.resize(0);
    size = 0;
  }

  #if js
  @:native("delete")
  #end
  public function delete_(key:K):Bool {
    final index = indexOf(key);
    if (index < 0) return false;
    items.splice(index, 1);
    size = items.length;
    return true;
  }

  public function entries():Array<Array<Dynamic>> return [for (item in items) [item.key, item.value]];

  public function forEach(callback:Dynamic):Void {
    for (item in items) _Runtime.callValue(callback, [item.value, item.key, this]);
  }

  public function get(key:K):Null<V> {
    final index = indexOf(key);
    return index < 0 ? null : items[index].value;
  }

  public function has(key:K):Bool return indexOf(key) >= 0;

  private function indexOf(key:K):Int {
    for (index in 0...items.length) if (items[index].key == key) return index;
    return -1;
  }

  public function iterator():Iterator<Array<Dynamic>> return entries().iterator();

  public function keys():Array<K> return [for (item in items) item.key];

  public function set(key:K, value:V):_Map<K, V> {
    final index = indexOf(key);
    if (index < 0) items.push({key: key, value: value}); else items[index].value = value;
    size = items.length;
    return this;
  }

  public function values():Array<V> return [for (item in items) item.value];
}
