# Question Bank v1 (Draft): Java, Spring, Databases, Microservices

*Your old interview notes, rewritten as situation-based questions in English and Arabic, grouped by topic, plus new questions. Everything is `draft`: review the model-answer points before using them in a real interview.*

## How to read this

Every question follows the same pattern:

- **EN / AR:** the situation-based question in both languages.
- **Listen for:** what a genuine answer contains.
- **Twist:** a follow-up that changes one condition. A memorized answer usually breaks here.
- **Red flag:** what a rehearsed or shallow answer sounds like.
- **Header line:** level (1 basic, 2 practical, 3 advanced, 4 troubleshooting and production, 5 architecture), question type, the next question by ID if the answer was weak (easier) or strong (harder), and which of your old questions it replaces.

IDs match the format in the agent prompt, so this content can be loaded into the app later. Not covered yet (next batch): Kafka, RabbitMQ, AWS, Docker and Kubernetes, Grafana/Loki/Prometheus, Keycloak/OAuth, networking, leadership, and the business-domain section.

## Corrections to your old notes

Several saved answers in your notes are wrong or outdated. They would make an interviewer reject a correct candidate or accept a wrong one. They are fixed in this bank:

1. **'Java passes objects by reference.'** No. Java always passes by value; for objects the value is a copy of the reference. (JAVA-OOP-L3-07)
2. **'Adding in the middle is O(1) for LinkedList.'** Only if you already hold the node or iterator. Reaching index i costs O(n), and ArrayList is often faster in practice. (JAVA-COL-L2-02)
3. **'HashMap index = hash % size.'** Real: the hash is spread (`h ^ h>>>16`), index is `(n-1) & hash` on a power-of-two table; buckets become red-black trees at 8 entries when the table has at least 64 slots; resize at load factor 0.75. (JAVA-COL-L3-05)
4. **'Permanent Generation stores metadata.'** Removed in Java 8 and replaced by Metaspace in native memory. (JAVA-JVM-L3-03)
5. **'Primitives live on the stack.'** Only local ones. A primitive field lives inside its object on the heap. (JAVA-JVM-L1-01)
6. **'Memory model' answered as heap, stack and GC.** The Java Memory Model is about visibility and ordering between threads (happens-before). Heap and stack are the JVM runtime layout. (JAVA-CONC-L3-04)
7. **'Oracle runs on one server; MongoDB has no joins and weak ACID.'** Outdated: Oracle has RAC and sharding; MongoDB has `$lookup` and multi-document transactions. Choose by access pattern, not slogans. (DB-L2-02)
8. **'What is idempotent, and how do you avoid it?'** Idempotency is something you build, not avoid. 'Disable the button' and 'cache it' do not protect against retries; an idempotency key with a unique constraint does. (API-L3-04)
9. **'Use Thread.yield() to avoid deadlocks.'** It does not. Use consistent lock ordering, `tryLock` with timeouts and smaller critical sections. (JAVA-CONC-L2-02)
10. **'Event sourcing = use Kafka instead of direct calls.'** That is event-driven messaging. Event sourcing stores state as a sequence of events. (MS-L3-03)
11. **Spring Boot CLI and XML contexts as 'essential components'.** Dated. Today the focus is auto-configuration, starters, actuator and Java config. (SPR-L1-01)
12. **`@MockBean`** is deprecated in recent Spring Boot versions in favour of `@MockitoBean`. Verify against the version you use. (SPR-L2-07)
13. **'Abstraction = default method implementation.'** Abstraction hides detail behind a contract; interfaces and abstract classes are only tools for it. (JAVA-OOP-L1-01)

## 1. Java OOP and language fundamentals (JAVA-OOP)

**JAVA-OOP-L1-01** · Level 1 · Scenario · harder: JAVA-OOP-L2-02 · replaces: 'Explain OOP principles', 'What are object oriented concepts?'

- **EN:** You are designing a payment module that must support cards, wallets and bank transfers, and new payment methods will be added later. Which OOP ideas would you use, and what does each one give you?
- **AR:** تصمم وحدة دفع يجب أن تدعم البطاقات والمحافظ الإلكترونية والتحويلات البنكية، وستضاف وسائل دفع جديدة لاحقا. ما مفاهيم OOP التي ستستخدمها وماذا تحقق لك كل واحدة منها؟
- **Listen for:** encapsulation (balance changed only through validated methods); abstraction (a `PaymentMethod` contract hides how each method works); polymorphism (the caller does not know the implementation); inheritance used with care, composition as an alternative; each idea tied to the example.
- **Twist (EN):** A teammate adds `if (type == WALLET)` checks in five places. Which principle is being violated and how would you fix it?
- **Twist (AR):** أضاف زميلك شروط `if (type == WALLET)` في خمسة أماكن. أي مبدأ تم كسره وكيف تصلح ذلك؟
- **Red flag:** four textbook definitions with no link to the example; calls abstraction 'default method implementation'.

**JAVA-OOP-L2-02** · Level 2 · Troubleshooting · easier: JAVA-OOP-L1-01 · harder: JAVA-OOP-L2-03 · replaces: 'Override vs overload', 'What is Polymorphism?'

- **EN:** `Shape` has `area()`. A developer writes `double area(int r)` in `Circle` instead of overriding `area()`. Everything compiles, but calling `shape.area()` on a `Circle` returns the wrong value. What happened, and how do you prevent this kind of bug?
- **AR:** الصف `Shape` فيه الدالة `area()`. كتب مطور في الصف `Circle` دالة `double area(int r)` بدلا من عمل override للدالة `area()`. الكود يُترجم بدون أخطاء لكن استدعاء `shape.area()` على كائن `Circle` يرجع قيمة خاطئة. ماذا حدث وكيف تمنع هذا النوع من الأخطاء؟
- **Listen for:** different parameters mean a new overload, not an override; overloads are chosen at compile time from static types, overrides at runtime by the real object (dynamic dispatch); `@Override` makes the compiler catch it; return type and access rules.
- **Twist (EN):** What if `area()` in the parent were `static` or `private`? Would the subclass method override it?
- **Twist (AR):** ماذا لو كانت `area()` في الأب `static` أو `private`؟ هل تعتبر دالة الابن override لها؟
- **Red flag:** recites 'overload = same name, different parameters' but cannot say when each is resolved; has never heard of method hiding.

**JAVA-OOP-L2-03** · Level 2 · Scenario · easier: JAVA-OOP-L2-02 · harder: JAVA-OOP-L3-05 · replaces: 'If you have interface B and class A and need to implement them in class C'

- **EN:** Class `C` must reuse behaviour already written in class `A` and also fulfil a contract defined by interface `B`. How do you build `C`? What happens if `A` and `B` both provide a method with the same signature?
- **AR:** يجب أن يعيد الصف `C` استخدام سلوك مكتوب في الصف `A` وأن يلتزم أيضا بعقد معرّف في الواجهة `B`. كيف تبني `C`؟ وماذا يحدث إذا قدّم `A` و`B` دالة بنفس التوقيع؟
- **Listen for:** `class C extends A implements B`; one superclass but many interfaces; a class method wins over an interface default; two conflicting defaults force `C` to override and call `B.super.method()`; interface vs abstract class (state, constructors); composition as an alternative.
- **Twist (EN):** Would you make `B` an abstract class instead? What do you lose?
- **Twist (AR):** هل تجعل `B` صفا مجردا (abstract class) بدلا من واجهة؟ ماذا تخسر؟
- **Red flag:** answers only 'dependency inversion' without showing the structure; unaware of default-method conflicts.

**JAVA-OOP-L2-04** · Level 2 · Code-reading · easier: JAVA-OOP-L2-02 · harder: JAVA-OOP-L3-07 · replaces: 'If class A extends class B, how can you access a method in B?'

- **EN:** A subclass overrides `save()` to add auditing, but after the change records are audited and never saved. What is the most likely cause and how do you fix it? Then: the parent constructor calls an overridable method that uses a field of the child. What happens?
- **AR:** صف ابن عمل override للدالة `save()` ليضيف التدقيق (auditing)، وبعد التعديل أصبحت السجلات تُدقَّق ولا تُحفظ. ما السبب الأرجح وكيف تصلحه؟ ثم: الـ constructor في الأب يستدعي دالة قابلة للـ override وتستخدم حقلا في الابن. ماذا يحدث؟
- **Listen for:** missing `super.save()`; constructor chaining; the child's fields are not initialised yet when the parent constructor runs (null or 0); avoid calling overridable methods in constructors.
- **Twist (EN):** How would you redesign it so subclasses cannot break the 'always save, then audit' order?
- **Twist (AR):** كيف تعيد تصميمه بحيث لا يستطيع أي صف ابن كسر ترتيب 'احفظ دائما ثم دقّق'؟
- **Red flag:** knows only the syntax `super.method()`; no idea about initialisation order. A strong answer reaches the Template Method idea (a `final` method calling a protected hook).

**JAVA-OOP-L3-05** · Level 3 · Scenario · easier: JAVA-OOP-L2-03 · harder: JAVA-CONC-L3-05 · replaces: 'What is an immutable class?', 'What are the benefits of an immutable class?'

- **EN:** A `Money` object is shared between threads and used as a `HashMap` key. Someone adds `setAmount()` 'for convenience'. What can break, and how do you design `Money` so it cannot happen?
- **AR:** الكائن `Money` مشترك بين عدة Threads ويُستخدم كمفتاح في `HashMap`. أضاف أحدهم الدالة `setAmount()` 'للتسهيل'. ما الذي قد ينكسر، وكيف تصمم `Money` بحيث لا يحدث ذلك؟
- **Listen for:** a mutated key changes its hash so lookups fail; races and visibility between threads; `final` class and fields; no setters; defensive copies; records.
- **Twist (EN):** `Money` has `final List<Fee> fees`. Is it immutable?
- **Twist (AR):** الصف `Money` يحتوي على `final List<Fee> fees`. هل هو immutable؟
- **Red flag:** lists the benefits of immutability but thinks `final` fields are enough (shallow vs deep immutability).

**JAVA-OOP-L3-06** · Level 3 · Troubleshooting · easier: JAVA-OOP-L2-02 · harder: JAVA-OOP-L3-07 · replaces: 'What is a String and why is it immutable?', 'Explain the String Pool'

- **EN:** A batch job that builds a report with `+=` inside a loop over millions of rows is very slow. Separately, a test that compares two strings with `==` passes on your laptop but fails in production. Explain both problems.
- **AR:** مهمة (batch job) تبني تقريرا باستخدام `+=` داخل حلقة على ملايين السجلات وهي بطيئة جدا. وفي مشكلة أخرى، اختبار يقارن نصين باستخدام `==` ينجح على جهازك لكنه يفشل في بيئة الإنتاج. اشرح المشكلتين.
- **Listen for:** every concatenation in a loop creates a new String (use `StringBuilder`); `==` compares references, `equals` compares content; literals are interned in the pool, runtime-built strings are not; pooling is safe only because of immutability (also hash caching, security, thread safety); the pool lives on the heap.
- **Twist (EN):** Is `"a" + "b" == "ab"` true? What if one side is a non-final variable?
- **Twist (AR):** هل `"a" + "b" == "ab"` تساوي true؟ وماذا لو كان أحد الطرفين متغيرا غير final؟
- **Red flag:** 'Strings are immutable because they are in the pool' (cause reversed); says `==` works 'sometimes' without knowing why.

**JAVA-OOP-L3-07** · Level 3 · Code-reading · easier: JAVA-OOP-L2-04 · replaces: 'Reference by type vs reference by value'

- **EN:** A method receives a `List<String>` and a `String`. It adds an item to the list and reassigns the string parameter. The caller sees the list changed but the string unchanged. Explain exactly why, and what this says about how Java passes arguments.
- **AR:** دالة تستقبل `List<String>` و`String`، فتضيف عنصرا إلى القائمة وتعيد إسناد متغير النص. المستدعي يرى القائمة قد تغيرت والنص لم يتغير. اشرح بدقة السبب وماذا يدل ذلك على طريقة تمرير Java للمعاملات.
- **Listen for:** Java always passes by value; for objects the value is a copy of the reference; changing the object through the copy is visible, reassigning the copy is not; String is immutable.
- **Twist (EN):** Write a `swap(a, b)` method for two objects. Why can't it work in Java?
- **Twist (AR):** اكتب دالة `swap(a, b)` لتبديل كائنين. لماذا لا يمكن أن تعمل في Java؟
- **Red flag:** 'objects are passed by reference' (very common wrong answer).

## 2. Collections and data structures (JAVA-COL)

**JAVA-COL-L1-01** · Level 1 · Scenario · harder: JAVA-COL-L2-02 · replaces: 'Different types of data structures', 'Set vs List', 'List vs ArrayList'

- **EN:** You must store the IDs of users who viewed a page: no duplicates, a fast 'has this user viewed it?' check, and later you need to show them in the order they arrived. Which collection do you choose and why? Why declare the variable as `List` or `Set` instead of `ArrayList`?
- **AR:** تريد تخزين معرفات المستخدمين الذين شاهدوا صفحة: بدون تكرار، مع فحص سريع 'هل شاهد هذا المستخدم الصفحة؟'، ولاحقا تحتاج عرضهم بترتيب وصولهم. أي collection تختار ولماذا؟ ولماذا تعرّف المتغير من النوع `List` أو `Set` وليس `ArrayList`؟
- **Listen for:** `LinkedHashSet` (uniqueness, O(1) contains, insertion order); `HashSet` has no order, `TreeSet` is sorted with O(log n); program to the interface; complexities stated, not just names.
- **Twist (EN):** Now the IDs must be shown sorted by ID instead. What changes?
- **Twist (AR):** الآن يجب عرض المعرفات مرتبة حسب الـ ID. ماذا يتغير؟
- **Red flag:** lists collection names with no complexity or ordering guarantees.

**JAVA-COL-L2-02** · Level 2 · Trade-off · easier: JAVA-COL-L1-01 · harder: JAVA-COL-L3-05 · replaces: 'ArrayList vs LinkedList; which is better to add in the middle?'

- **EN:** A teammate replaces an `ArrayList` with a `LinkedList` because 'inserting in the middle is O(1)'. The service becomes slower. Why might that happen, and when would `LinkedList` really help?
- **AR:** استبدل زميلك `ArrayList` بـ `LinkedList` لأن 'الإدراج في المنتصف O(1)'، فأصبحت الخدمة أبطأ. لماذا قد يحدث هذا ومتى يفيد `LinkedList` فعلا؟
- **Listen for:** finding index i in a LinkedList is O(n); O(1) only when you already hold an iterator or node; ArrayList shifts elements with a fast `arraycopy` and has cache locality; LinkedList node overhead and GC pressure; `ArrayDeque` is usually the better queue.
- **Twist (EN):** You remove elements while iterating and you hold a `ListIterator`. Does your answer change?
- **Twist (AR):** أنت تحذف عناصر أثناء المرور عليها وتحمل `ListIterator`. هل يتغير جوابك؟
- **Red flag:** repeats 'LinkedList O(1), ArrayList O(n)' without the cost of reaching the position.

**JAVA-COL-L2-03** · Level 2 · Scenario · easier: JAVA-COL-L1-01 · harder: JAVA-COL-L3-05 · replaces: 'Sort a list of objects by age', 'Comparable vs Comparator'

- **EN:** You have a list of employees (name, age, salary). Today the report sorts by age; next month the business wants name, then salary descending, and each user can choose. How do you implement it, and where do `Comparable` and `Comparator` fit?
- **AR:** لديك قائمة موظفين (الاسم، العمر، الراتب). التقرير اليوم يرتب حسب العمر، والشهر القادم تريد الإدارة الترتيب حسب الاسم ثم الراتب تنازليا، ويختار كل مستخدم الترتيب. كيف تنفذ ذلك، وأين يدخل `Comparable` و`Comparator`؟
- **Listen for:** `Comparator.comparingInt(Employee::getAge)`, `thenComparing`, `reversed()`; `Comparable` is one natural order inside the class, `Comparator` is external with many strategies; consistency with `equals` for `TreeSet` and `TreeMap`; null handling.
- **Twist (EN):** Two employees have the same age and you put them in a `TreeSet` sorted only by age. What happens?
- **Twist (AR):** موظفان لهما نفس العمر وضعتهما في `TreeSet` مرتب حسب العمر فقط. ماذا يحدث؟
- **Red flag:** knows only the table of differences and cannot write a comparator chain; is surprised that one employee disappears.

**JAVA-COL-L2-04** · Level 2 · Scenario · easier: JAVA-COL-L1-01 · harder: JAVA-CONC-L3-05 · replaces: 'Cars in a one-lane tunnel: which data structure?', 'FIFO vs LIFO'

- **EN:** An editor keeps the last 50 actions: new actions are added at one end, the oldest is dropped from the other end when the limit is reached, and 'undo' takes the newest. Which structure fits, and why not `Stack`?
- **AR:** محرر نصوص يحتفظ بآخر 50 إجراء: تُضاف الإجراءات الجديدة من طرف، ويُحذف الأقدم من الطرف الآخر عند تجاوز الحد، والتراجع (undo) يأخذ الأحدث. ما البنية المناسبة ولماذا لا نستخدم `Stack`؟
- **Listen for:** `Deque` / `ArrayDeque` (both ends O(1)); LIFO (stack) vs FIFO (queue); `Stack` extends `Vector`, is synchronized and legacy; `LinkedList` also implements `Deque`.
- **Twist (EN):** Now many threads add actions at the same time. What do you change?
- **Twist (AR):** الآن عدة Threads تضيف إجراءات في نفس الوقت. ماذا تغير؟
- **Red flag:** says 'Dequeue' as a word with no operations or complexities; does not know a concurrent deque exists.

**JAVA-COL-L3-05** · Level 3 · Troubleshooting · easier: JAVA-COL-L2-02 · harder: JAVA-COL-L4-06 · replaces: 'HashMap: explain how it works'

- **EN:** Lookups in a `HashMap`-based cache get slower as the data grows, and a thread dump shows threads busy inside `HashMap.get`. Walk me through how `get` works internally and what could cause the slowdown.
- **AR:** عمليات البحث في cache مبني على `HashMap` تصبح أبطأ كلما كبرت البيانات، والـ thread dump يظهر Threads مشغولة داخل `HashMap.get`. اشرح كيف تعمل `get` داخليا وما الذي قد يسبب هذا البطء.
- **Listen for:** `hashCode`, hash spreading, index `(n-1) & hash` on a power-of-two table; a bucket is a linked list that becomes a red-black tree at 8 entries (table of at least 64); `equals` check; resize at load factor 0.75 doubles the table and rehashes; slowdown from poor `hashCode` collisions.
- **Twist (EN):** All keys return the same `hashCode()`. What is the complexity before and after Java 8, and what must the key satisfy for the tree to help?
- **Twist (AR):** كل المفاتيح تُرجع نفس قيمة `hashCode()`. ما التعقيد قبل Java 8 وبعده، وماذا يجب أن يتحقق في المفتاح لتفيد الشجرة؟
- **Red flag:** 'hash % size, linked list for collisions' and stops; cannot explain resizing or why capacity is a power of two.

**JAVA-COL-L4-06** · Level 4 · Troubleshooting · easier: JAVA-COL-L3-05 · harder: JAVA-CONC-L3-05

- **EN:** In production, `cache.get(key)` sometimes returns `null` for a key you are sure was inserted, and once the service hit 100% CPU. The cache is a plain `HashMap` and the keys are custom objects. What are your hypotheses and how do you confirm them?
- **AR:** في الإنتاج، `cache.get(key)` يرجع أحيانا `null` لمفتاح أنت متأكد أنه أُدخل، ومرة وصلت الخدمة إلى 100% CPU. الـ cache هو `HashMap` عادي والمفاتيح كائنات مخصصة. ما فرضياتك وكيف تتحقق منها؟
- **Listen for:** mutable key fields changing the hash; `equals` and `hashCode` inconsistent; concurrent modification of a non-thread-safe `HashMap` (lost entries, corrupted buckets, infinite loops in old versions); thread dump, heap dump and code review of the key class; fix with immutable keys and `ConcurrentHashMap`.
- **Twist (EN):** You switch to `Collections.synchronizedMap`. Is `if (!map.containsKey(k)) map.put(k, v)` safe now?
- **Twist (AR):** انتقلت إلى `Collections.synchronizedMap`. هل `if (!map.containsKey(k)) map.put(k, v)` آمن الآن؟
- **Red flag:** blames 'memory' or 'GC' without any hypothesis about keys or concurrency; does not see the check-then-act race (use `putIfAbsent` or `computeIfAbsent`).

## 3. JVM, memory and garbage collection (JAVA-JVM)

**JAVA-JVM-L1-01** · Level 1 · Scenario · harder: JAVA-JVM-L2-02 · replaces: 'Primitives are stored in the stack, objects in the heap...', 'How does the memory model work?'

- **EN:** A junior says: 'primitives live on the stack and objects on the heap, so `int count` as a field of an object is on the stack.' Is that correct? Where does each piece of data live, and who cleans it up?
- **AR:** يقول مطور مبتدئ: 'الأنواع الأولية (primitives) تعيش في الـ stack والكائنات في الـ heap، لذلك `int count` الذي هو حقل داخل كائن موجود في الـ stack'. هل هذا صحيح؟ أين يعيش كل جزء من البيانات ومن ينظفه؟
- **Listen for:** local variables and references live in the thread's stack frame; objects, including their primitive fields, live on the heap; each thread has its own stack; stack memory is freed when the method returns, the heap is reclaimed by GC when objects are unreachable.
- **Twist (EN):** What happens when a method calls itself endlessly, compared with continuously adding objects to a static list?
- **Twist (AR):** ماذا يحدث عندما تستدعي دالة نفسها بلا نهاية، مقارنة بإضافة كائنات باستمرار إلى قائمة static؟
- **Red flag:** believes 'primitive = always stack'; cannot connect the two cases to `StackOverflowError` and `OutOfMemoryError`.

**JAVA-JVM-L2-02** · Level 2 · Troubleshooting · easier: JAVA-JVM-L1-01 · harder: JAVA-JVM-L3-03 · replaces: 'Is it possible to call garbage collection? Is it good practice?'

- **EN:** Someone adds `System.gc()` after every batch 'to free memory', and later the p99 latency gets worse. Is calling it a good idea? What does it actually do?
- **AR:** أضاف أحدهم `System.gc()` بعد كل batch 'لتحرير الذاكرة'، ولاحقا ساءت latency عند p99. هل استدعاؤها فكرة جيدة؟ وماذا تفعل فعلا؟
- **Listen for:** it is only a request to the JVM; it commonly triggers a full stop-the-world collection; the GC already runs when needed; `-XX:+DisableExplicitGC`; rare legitimate uses (tests, benchmarks); some libraries (RMI) call it.
- **Twist (EN):** How would you prove that explicit GC calls are causing the pauses?
- **Twist (AR):** كيف تثبت أن استدعاءات GC الصريحة هي سبب التوقفات (pauses)؟
- **Red flag:** 'it forces GC' or 'it is just a hint so it does nothing'; no mention of GC logs (`-Xlog:gc*`) showing the cause.

**JAVA-JVM-L3-03** · Level 3 · Scenario · easier: JAVA-JVM-L2-02 · harder: JAVA-JVM-L4-04 · replaces: 'Young, Old and Permanent Generation', 'Generational GC'

- **EN:** After upgrading from Java 7 to Java 17, your `-XX:MaxPermSize` flag is ignored, and a different memory region grows in a service that loads many classes. Explain what changed in JVM memory and what you should monitor now.
- **AR:** بعد الترقية من Java 7 إلى Java 17 أصبح الخيار `-XX:MaxPermSize` يُتجاهل، وبدأت منطقة ذاكرة أخرى تكبر في خدمة تحمّل الكثير من الـ classes. اشرح ما الذي تغير في ذاكرة JVM وما الذي يجب مراقبته الآن.
- **Listen for:** PermGen was removed in Java 8; Metaspace lives in native memory and is unbounded by default (`-XX:MaxMetaspaceSize`); interned strings and statics are on the heap; young and old generations, survivor spaces, promotion, minor vs major GC; classloader leaks on redeploys.
- **Twist (EN):** In a container, which memory regions beyond the heap need a limit?
- **Twist (AR):** داخل container، أي مناطق ذاكرة غير الـ heap تحتاج إلى حد أقصى؟
- **Red flag:** still describes PermGen as current; recites generation names without explaining how objects move between them. A strong answer adds Metaspace, code cache, thread stacks and direct buffers.

**JAVA-JVM-L4-04** · Level 4 · Troubleshooting · easier: JAVA-JVM-L3-03 · harder: JAVA-JVM-L4-05

- **EN:** A service's heap usage climbs steadily over days, GC runs more and more often, and finally `OutOfMemoryError: Java heap space` appears. Restarting 'fixes' it for a while. How do you investigate?
- **AR:** استهلاك الـ heap في خدمة يرتفع تدريجيا على مدى أيام، وتعمل GC بشكل متكرر أكثر، وأخيرا يظهر `OutOfMemoryError: Java heap space`. إعادة التشغيل 'تحل' المشكلة لفترة. كيف تحقق؟
- **Listen for:** GC logs and metrics showing old generation not shrinking after full GCs; heap dump (`-XX:+HeapDumpOnOutOfMemoryError`, `jmap`, `jcmd`); analysis with Eclipse MAT or VisualVM (dominator tree, paths to GC roots); typical leaks: unbounded static caches, listeners never removed, `ThreadLocal` in thread pools, unclosed resources; compare two dumps; verify the fix.
- **Twist (EN):** The heap dump is 12 GB and does not open on your laptop. What do you do?
- **Twist (AR):** حجم الـ heap dump هو 12 GB ولا يُفتح على جهازك. ماذا تفعل؟
- **Red flag:** 'increase `-Xmx`'; never mentions a heap dump or what object is retained and why.

**JAVA-JVM-L4-05** · Level 4 · Troubleshooting · easier: JAVA-JVM-L4-04

- **EN:** Your API's p99 latency spikes every few minutes while CPU stays low. GC logs show long pauses. How do you decide what to change?
- **AR:** ترتفع latency عند p99 في الـ API كل بضع دقائق بينما الـ CPU منخفض. سجلات GC تظهر توقفات (pauses) طويلة. كيف تقرر ما الذي تغيره؟
- **Listen for:** reading the GC logs (pause cause, young vs full, allocation rate, promotion); reducing allocation or large objects; right-sizing the heap; collector choice (G1 default, ZGC or Shenandoah for low pause, Parallel for throughput); measure before and after; no blind flag tuning.
- **Twist (EN):** The same service runs in a container limited to one CPU. What changes in your analysis?
- **Twist (AR):** نفس الخدمة تعمل داخل container محدود بمعالج واحد. ماذا يتغير في تحليلك؟
- **Red flag:** lists GC algorithm names without a method; 'switch to ZGC' as the first step.

## 4. Exceptions and modern Java (JAVA-EXC, JAVA-FP)

**JAVA-EXC-L2-01** · Level 2 · Scenario · harder: JAVA-EXC-L3-02 · replaces: 'Types of exceptions in Java', 'Categories of exceptions'

- **EN:** Your service layer calls a repository that throws `SQLException`. Should you declare it, catch it, wrap it, or let it propagate? Explain using checked and unchecked exceptions, and say where it should finally become an HTTP response.
- **AR:** طبقة الـ service تستدعي repository يرمي `SQLException`. هل تعلنه بـ throws أم تلتقطه أم تغلفه أم تتركه ينتشر؟ اشرح باستخدام checked و unchecked exceptions وحدد أين يجب أن يتحول أخيرا إلى استجابة HTTP.
- **Listen for:** checked = compiler forces handling (recoverable situations), unchecked = programming or runtime errors, `Error` is not caught; wrap with the cause into a domain exception without leaking SQL details; never swallow; one central place (`@ControllerAdvice`) maps exceptions to responses; Spring translates to `DataAccessException`.
- **Twist (EN):** Your wrapper exception is checked and a `@Transactional` method throws it. Does the transaction roll back?
- **Twist (AR):** الاستثناء الذي غلّفت به checked ودالة `@Transactional` ترميه. هل تحدث عملية rollback؟
- **Red flag:** lists exception class names only; writes empty `catch` blocks. A strong answer knows rollback happens by default only for unchecked exceptions (`rollbackFor`).

**JAVA-EXC-L3-02** · Level 3 · Code-reading · easier: JAVA-EXC-L2-01

- **EN:** Review this logic: `try { process(); } catch (Exception e) { log.error("failed"); } finally { return result; }`. What problems will you see in production?
- **AR:** راجع هذا المنطق: `try { process(); } catch (Exception e) { log.error("failed"); } finally { return result; }`. ما المشكلات التي ستراها في الإنتاج؟
- **Listen for:** the exception and stack trace are lost (log the exception itself); `return` inside `finally` swallows exceptions; catching `Exception` is too broad; the caller never learns about the failure; resources closed with try-with-resources; `InterruptedException` handling.
- **Twist (EN):** `close()` throws while the body of a try-with-resources also throws. Which exception does the caller see?
- **Twist (AR):** الدالة `close()` ترمي استثناء بينما جسم try-with-resources يرمي استثناء أيضا. أي استثناء يراه المستدعي؟
- **Red flag:** sees nothing wrong with a swallowed exception; has never heard of suppressed exceptions.

**JAVA-FP-L2-03** · Level 2 · Scenario · harder: JAVA-FP-L3-04 · replaces: 'What did Java 8 introduce?', 'What are functional interfaces?'

- **EN:** You inherit a 40-line loop that filters orders, groups them by customer and sums the amounts. Describe how you would rewrite it using Java 8+ features, and when you would NOT use streams.
- **AR:** ورثت حلقة من 40 سطرا تفلتر الطلبات وتجمعها حسب العميل وتجمع المبالغ. صف كيف تعيد كتابتها باستخدام ميزات Java 8 وما بعدها، ومتى لا تستخدم streams.
- **Listen for:** `stream().filter(...).collect(groupingBy(...))` with a downstream collector; lambdas, method references and functional interfaces (`Predicate`, `Function`, `Supplier`, `Consumer`); `Optional`; `java.time`; avoid streams for tiny loops, complex control flow, or checked exceptions; money in `BigDecimal`, not `double`.
- **Twist (EN):** What is a functional interface, and can you write your own?
- **Twist (AR):** ما هي functional interface وهل يمكنك كتابة واحدة بنفسك؟
- **Red flag:** lists 'Java 8 features' by name without writing a pipeline; a strong answer says one abstract method, `@FunctionalInterface`, default methods allowed.

**JAVA-FP-L3-04** · Level 3 · Troubleshooting · easier: JAVA-FP-L2-03

- **EN:** A developer switches a stream to `parallelStream()` inside a web request to 'make it faster', and the latency becomes erratic. Why?
- **AR:** حوّل مطور stream إلى `parallelStream()` داخل طلب ويب 'ليصبح أسرع' وأصبحت latency غير مستقرة. لماذا؟
- **Listen for:** the common ForkJoinPool is shared by the whole JVM; overhead on small data; blocking I/O inside a parallel stream starves the pool; shared mutable state; ordering; measure with a benchmark; use a dedicated executor if needed.
- **Twist (EN):** He adds results to an `ArrayList` inside `forEach`. What goes wrong?
- **Twist (AR):** هو يضيف النتائج إلى `ArrayList` داخل `forEach`. ما الذي يحدث من خطأ؟
- **Red flag:** 'parallel is always faster with more cores'; does not know to use `collect` instead of mutating shared state.

## 5. Multithreading and concurrency (JAVA-CONC)

**JAVA-CONC-L1-01** · Level 1 · Scenario · harder: JAVA-CONC-L2-02 · replaces: 'Have you used multithreading?', 'Thread safety'

- **EN:** You have a Java application processing multiple requests at the same time. What problems might occur when several threads access shared data?
- **AR:** لديك تطبيق Java يعالج عدة طلبات في نفس الوقت. ما المشكلات التي قد تحدث عندما تصل عدة Threads إلى نفس البيانات المشتركة؟
- **Listen for:** race conditions and lost updates (`count++` is not atomic); visibility problems; check-then-act; inconsistent state; deadlocks. Ideally a concrete interleaving of two threads.
- **Twist (EN):** The shared counter is only read by a monitoring thread, which never writes to it. Do you still need synchronization?
- **Twist (AR):** العداد المشترك يُقرأ فقط من Thread المراقبة ولا يكتب عليه أبدا. هل ما زلت تحتاج إلى synchronization؟
- **Red flag:** only says 'use synchronized' and cannot explain why `count++` fails; ignores visibility.

**JAVA-CONC-L2-02** · Level 2 · Troubleshooting · easier: JAVA-CONC-L1-01 · harder: JAVA-CONC-L3-04 · replaces: 'What is a deadlock and how do you overcome it?', 'What is starvation?'

- **EN:** One thread transfers money from account A to B while another transfers from B to A, and each locks the source account first. Under load, requests hang and never complete. What is happening, how do you prove it, and how do you fix it?
- **AR:** Thread يحوّل مبلغا من الحساب A إلى B بينما Thread آخر يحوّل من B إلى A، وكل منهما يقفل حساب المصدر أولا. تحت الضغط تتعلق الطلبات ولا تكتمل. ماذا يحدث وكيف تثبت ذلك وكيف تعالجه؟
- **Listen for:** circular wait on two locks; a thread dump (`jstack`) reports a Java-level deadlock; fixes: a global lock order (for example by account id), `tryLock` with timeout, smaller critical sections, avoiding nested locks. `Thread.yield()` does not help.
- **Twist (EN):** No thread is blocked and the CPU is idle, but low-priority threads never get any work. What is this called and how does it differ from a deadlock?
- **Twist (AR):** لا يوجد Thread محظور والـ CPU خامل، لكن الـ Threads ذات الأولوية المنخفضة لا تحصل على أي عمل. ماذا يسمى ذلك وبماذا يختلف عن deadlock؟
- **Red flag:** defines deadlock correctly but cannot read a thread dump or propose a fix; suggests `Thread.yield()` or `sleep`. A strong answer names starvation (and may add livelock and unfair locks).

**JAVA-CONC-L2-03** · Level 2 · Scenario · easier: JAVA-CONC-L1-01 · harder: JAVA-CONC-L3-06 · replaces: 'extends Thread vs implements Runnable'

- **EN:** A web endpoint creates `new Thread(...)` for every request. It works in testing, then the server runs out of memory under load. What is wrong, and what would you use instead? Why do many teams prefer `Runnable` or `Callable` over extending `Thread`?
- **AR:** نقطة نهاية ويب تنشئ `new Thread(...)` لكل طلب. تعمل في الاختبار ثم تنفد ذاكرة الخادم تحت الضغط. ما المشكلة وماذا تستخدم بدلا منها؟ ولماذا تفضل فرق كثيرة `Runnable` أو `Callable` على وراثة `Thread`؟
- **Listen for:** a thread per request is expensive and unbounded (stack memory, creation cost, context switches); `ExecutorService` with a bounded pool and queue and a rejection policy; `Callable` and `Future` return results and exceptions; separate the task from how it runs; single inheritance; shut the executor down; virtual threads for blocking I/O in Java 21.
- **Twist (EN):** How many threads should the pool have for CPU-bound work, and how many for work that mostly waits on a database?
- **Twist (AR):** كم عدد الـ Threads في الـ pool للعمل المعتمد على الـ CPU، وكم للعمل الذي ينتظر قاعدة البيانات في الغالب؟
- **Red flag:** knows the `Thread` vs `Runnable` syntax but never mentions pools, queues or limits; a strong answer says roughly the number of cores for CPU work, more for waiting work, and measures.

**JAVA-CONC-L3-04** · Level 3 · Troubleshooting · easier: JAVA-CONC-L2-02 · harder: JAVA-CONC-L3-05 · replaces: 'How does the memory model work?'

- **EN:** A worker thread loops `while (!stopped) { ... }` and another thread sets `stopped = true`, but the worker never stops on the production JVM. The code 'works on my machine'. Why?
- **AR:** Thread عامل يدور في حلقة `while (!stopped) { ... }` وThread آخر يضبط `stopped = true`، لكن العامل لا يتوقف في JVM الإنتاج، والكود 'يعمل على جهازي'. لماذا؟
- **Listen for:** visibility and instruction reordering; the Java Memory Model and happens-before; `volatile` guarantees visibility but not atomicity; the JIT may hoist the read out of the loop; alternatives: `AtomicBoolean`, `synchronized`, `interrupt()`.
- **Twist (EN):** Is `volatile int count; count++` safe when called by many threads?
- **Twist (AR):** هل `volatile int count; count++` آمن عند استدعائه من عدة Threads؟
- **Red flag:** answers with heap, stack and GC when asked about the 'memory model' (confuses JVM layout with the JMM).

**JAVA-CONC-L3-05** · Level 3 · Trade-off · easier: JAVA-CONC-L3-04 · harder: JAVA-CONC-L4-07 · replaces: 'Which data types are thread-safe?'

- **EN:** You need a shared cache of user sessions updated by many threads. Compare `Hashtable`, `Collections.synchronizedMap`, `ConcurrentHashMap` and an immutable map that you replace on every change. Which would you pick?
- **AR:** تحتاج cache مشتركا لجلسات المستخدمين تُحدّثه عدة Threads. قارن بين `Hashtable` و`Collections.synchronizedMap` و`ConcurrentHashMap` وخريطة immutable تستبدلها عند كل تغيير. أيها تختار؟
- **Listen for:** one coarse lock vs fine-grained locking and CAS in `ConcurrentHashMap`; atomic compound operations (`computeIfAbsent`, `merge`); iteration semantics (weakly consistent vs fail-fast); no null keys or values in `ConcurrentHashMap`; copy-on-write for read-mostly data; thread-safe collections do not make a multi-step operation atomic.
- **Twist (EN):** There are thousands of readers and one rare writer. Does your choice change?
- **Twist (AR):** يوجد آلاف القراء وكاتب واحد نادر. هل يتغير اختيارك؟
- **Red flag:** lists 'thread-safe types' by name; assumes a thread-safe collection makes the whole operation safe.

**JAVA-CONC-L3-06** · Level 3 · Scenario · easier: JAVA-CONC-L2-03

- **EN:** A product page needs data from three remote services (pricing, stock, reviews). Called one after another it takes 900 ms. How do you reduce the latency with `CompletableFuture`, and what happens if one service is slow or fails?
- **AR:** صفحة منتج تحتاج بيانات من ثلاث خدمات بعيدة (الأسعار، المخزون، التقييمات). الاستدعاء المتتابع يستغرق 900 ms. كيف تخفض الزمن باستخدام `CompletableFuture` وماذا يحدث إذا كانت إحدى الخدمات بطيئة أو فشلت؟
- **Listen for:** `supplyAsync` with a custom executor, `thenCombine` or `allOf`; timeouts (`orTimeout`, `completeOnTimeout`); `exceptionally` or `handle` with fallbacks; avoid blocking `join` inside the pool and avoid the common pool for I/O; propagate context such as MDC; total latency is about the slowest call.
- **Twist (EN):** One of the three results is optional. How does the page behave?
- **Twist (AR):** إحدى النتائج الثلاث اختيارية. كيف تتصرف الصفحة؟
- **Red flag:** only knows `supplyAsync(...).get()` (blocking immediately); no error handling or timeouts.

**JAVA-CONC-L4-07** · Level 4 · Troubleshooting · easier: JAVA-CONC-L3-05 · harder: JAVA-CONC-L5-08

- **EN:** Your application uses `synchronized` methods, but throughput drops sharply under heavy load. How do you investigate and improve it?
- **AR:** التطبيق يستخدم دوال `synchronized` لكن الأداء ينخفض بشكل ملحوظ تحت الضغط. كيف تحلل المشكلة وتحسن الأداء؟
- **Listen for:** thread dumps and profiling (BLOCKED threads, JFR lock profile); shrink the critical section; lock striping or `ConcurrentHashMap`; atomics and `LongAdder`; read-write locks; immutability; never do I/O while holding a lock; measure before and after.
- **Twist (EN):** The critical section calls a remote service. What do you do?
- **Twist (AR):** الجزء المحمي بالقفل يستدعي خدمة بعيدة. ماذا تفعل؟
- **Red flag:** replaces `synchronized` with `ReentrantLock` and expects a speed-up without measuring contention.

**JAVA-CONC-L5-08** · Level 5 · Trade-off · easier: JAVA-CONC-L4-07

- **EN:** How would you decide between `synchronized`, `ReentrantLock`, `AtomicInteger` and concurrent data structures for a new component? Explain the trade-offs.
- **AR:** كيف تختار بين `synchronized` و`ReentrantLock` و`AtomicInteger` وConcurrent Data Structures لمكوّن جديد؟ اشرح المميزات والتنازلات.
- **Listen for:** simplicity first; `ReentrantLock` for `tryLock`, timeouts, fairness and multiple conditions; atomics for a single variable with CAS (retries under contention, `LongAdder`); concurrent collections for shared maps and queues; prefer immutability and thread confinement; document invariants.
- **Twist (EN):** You must update two related counters atomically. Which tool do you use and why?
- **Twist (AR):** يجب تحديث عدّادين مرتبطين بشكل atomic. أي أداة تستخدم ولماذا؟
- **Red flag:** 'always use the newest or fastest one'; no discussion of contention or correctness of multi-variable invariants.

## 6. Spring and Spring Boot (SPR)

**SPR-L1-01** · Level 1 · Scenario · harder: SPR-L2-02 · replaces: 'Difference between Spring Framework and Spring Boot', 'Essential components in Spring Boot'

- **EN:** Your team inherits a Spring application configured with XML. What does moving to Spring Boot change, and what stays the same?
- **AR:** ورث فريقك تطبيق Spring مضبوطا بملفات XML. ماذا يتغير عند الانتقال إلى Spring Boot وماذا يبقى كما هو؟
- **Listen for:** Boot is opinionated Spring: starters with curated dependency versions, auto-configuration, embedded server, externalized configuration, actuator; the Spring core (IoC, DI, AOP, MVC, transactions) is unchanged; Java config replaces XML.
- **Twist (EN):** A starter creates a `DataSource` bean you never configured. How do you find out why, and how do you turn it off?
- **Twist (AR):** أحد الـ starters أنشأ bean من نوع `DataSource` لم تضبطه أنت. كيف تعرف السبب وكيف توقفه؟
- **Red flag:** 'Boot is lighter or faster' with no mention of auto-configuration; treats the Boot CLI or XML contexts as essential.

**SPR-L2-02** · Level 2 · Scenario · easier: SPR-L1-01 · harder: SPR-L2-03 · replaces: 'What kind of dependency injection?', 'Types of @Autowired', 'What is dependency injection?'

- **EN:** A service uses field injection (`@Autowired` on fields). Unit tests are awkward and a circular dependency crashes the app at startup. Which injection style would you use and why?
- **AR:** خدمة تستخدم field injection (`@Autowired` على الحقول). كتابة unit tests صعبة وهناك circular dependency توقف التطبيق عند الإقلاع. أي أسلوب حقن تستخدم ولماذا؟
- **Listen for:** constructor injection (immutability, required dependencies, tests without Spring, cycles are exposed), setter injection for optional ones, field injection discouraged; a cycle is a design smell and `@Lazy` is only a workaround.
- **Twist (EN):** Two beans implement the same interface and the app fails with `NoUniqueBeanDefinitionException`. How do you fix it?
- **Twist (AR):** Beanان يطبقان نفس الواجهة ويفشل التطبيق بخطأ `NoUniqueBeanDefinitionException`. كيف تصلح ذلك؟
- **Red flag:** knows only `@Autowired`; cannot name the injection types or `@Primary`, `@Qualifier`, or injecting a `List` of implementations.

**SPR-L2-03** · Level 2 · Scenario · easier: SPR-L2-02 · harder: SPR-L3-04 · replaces: 'What is the IoC container?', 'What is the application context?', 'Spring Bean Factory', 'Types of Spring context'

- **EN:** A new developer asks: 'Nobody calls `new` on my `@Service` classes, so who creates them and when?' Explain what the container does at startup, including `BeanFactory` vs `ApplicationContext` and bean scopes.
- **AR:** يسأل مطور جديد: 'لا أحد يستدعي `new` على الصفوف `@Service` عندي، فمن ينشئها ومتى؟' اشرح ما يفعله الـ container عند الإقلاع، بما في ذلك الفرق بين `BeanFactory` و`ApplicationContext` وأنواع الـ scopes.
- **Listen for:** component scanning finds bean definitions, the container instantiates and wires them, bean post-processors run, singletons are created eagerly at startup; `ApplicationContext` extends `BeanFactory` with events, i18n, resource loading and eager initialisation; scopes: singleton, prototype, request, session.
- **Twist (EN):** A singleton bean has a prototype bean injected. Does it get a new instance on every call?
- **Twist (AR):** Bean من نوع singleton تم حقن bean من نوع prototype فيه. هل يحصل على نسخة جديدة في كل استدعاء؟
- **Red flag:** repeats the definition 'the IoC container manages beans'; unaware that singleton injection freezes the prototype (needs `ObjectProvider` or a scoped proxy).

**SPR-L3-04** · Level 3 · Troubleshooting · easier: SPR-L2-03 · harder: SPR-L3-05 · replaces: 'Bean lifecycle', 'Stateless vs stateful'

- **EN:** A `@Service` keeps a field `currentUser` that is set at the start of each request. Under load, users occasionally see other users' data. Why, and how do you fix it?
- **AR:** `@Service` يحتفظ بحقل `currentUser` يُضبط في بداية كل طلب. تحت الضغط يرى بعض المستخدمين بيانات مستخدمين آخرين. لماذا وكيف تصلح ذلك؟
- **Listen for:** singleton scope means one instance shared by all request threads; shared mutable state; keep beans stateless and pass data as parameters; request scope or `ThreadLocal` (with cleanup) only if really needed.
- **Twist (EN):** Where would you open a resource once at startup and close it at shutdown, and in what order do constructor, injection and init run?
- **Twist (AR):** أين تفتح مورداً مرة واحدة عند الإقلاع وتغلقه عند الإيقاف، وبأي ترتيب يعمل constructor والحقن والتهيئة؟
- **Red flag:** 'add `synchronized` to the field'. A strong answer knows `@PostConstruct` and `@PreDestroy` and the order: constructor, injection, post-processors, init, ready, destroy.

**SPR-L3-05** · Level 3 · Troubleshooting · easier: SPR-L3-04 · harder: SPR-L4-09 · replaces: 'What is Aspect Oriented Programming?', 'What is reflection in Spring Boot?'

- **EN:** A method annotated `@Transactional` calls another `@Transactional(propagation = REQUIRES_NEW)` method in the same class. The second transaction never starts, and an exception thrown late does not roll back what you expected. Explain.
- **AR:** دالة عليها `@Transactional` تستدعي دالة أخرى في نفس الصف عليها `@Transactional(propagation = REQUIRES_NEW)`. المعاملة الثانية لا تبدأ أبدا، واستثناء يُرمى متأخرا لا يسبب rollback كما توقعت. اشرح.
- **Listen for:** Spring AOP works through proxies (JDK dynamic proxy or CGLIB); advice applies only to calls that go through the proxy, so self-invocation bypasses it; private and final methods; default rollback only for unchecked exceptions; fixes: move the method to another bean, `TransactionTemplate`; AOP terms: aspect, advice, pointcut, join point; typical uses: transactions, security, logging.
- **Twist (EN):** Should a transaction stay open while calling a remote REST service? Why or why not?
- **Twist (AR):** هل يجب أن تبقى المعاملة مفتوحة أثناء استدعاء خدمة REST بعيدة؟ ولماذا؟
- **Red flag:** defines AOP terms but has never heard of proxies or self-invocation; says 'Spring uses reflection' without explaining what it does with it.

**SPR-L2-06** · Level 2 · Design · easier: SPR-L1-01 · harder: SPR-L2-07 · replaces: '@RequestMapping vs @GetMapping'

- **EN:** Your team uses `@RequestMapping(method = ...)` everywhere and a new colleague asks why others use `@GetMapping`. Explain the difference, then design the controller for: list orders, get one order, create an order, cancel an order.
- **AR:** فريقك يستخدم `@RequestMapping(method = ...)` في كل مكان، ويسأل زميل جديد لماذا يستخدم الآخرون `@GetMapping`. اشرح الفرق ثم صمم الـ controller للعمليات: عرض الطلبات، جلب طلب، إنشاء طلب، إلغاء طلب.
- **Listen for:** `@GetMapping` and similar are composed shortcuts for `@RequestMapping(method = GET)`; `@RestController` = `@Controller` + `@ResponseBody`; `@PathVariable`, `@RequestParam`, `@RequestBody`, `@Valid`; correct verbs and status codes (201 with Location); DTOs instead of entities; a global exception handler.
- **Twist (EN):** The request body fails validation. What status and body does the client get, and who builds it?
- **Twist (AR):** جسم الطلب لا يجتاز التحقق (validation). ما الحالة والمحتوى الذي يحصل عليه العميل ومن يبنيه؟
- **Red flag:** only 'GetMapping is shorter'; returns entities directly; no error handling design.

**SPR-L2-07** · Level 2 · Design · easier: SPR-L2-06 · harder: SPR-L3-08 · replaces: 'What are you using for unit testing?'

- **EN:** You wrote an `OrderService` that uses a repository and calls a payment client. How do you test it at three levels: a fast unit test, a web-layer test and a full integration test? What do you mock and what do you keep real?
- **AR:** كتبت `OrderService` يستخدم repository ويستدعي payment client. كيف تختبره على ثلاثة مستويات: unit test سريع، واختبار لطبقة الويب، واختبار تكامل كامل؟ ماذا تعمل له mock وماذا تتركه حقيقيا؟
- **Listen for:** JUnit 5 and Mockito with no Spring context for unit tests; `@WebMvcTest` with MockMvc for the web slice; `@SpringBootTest` with Testcontainers for a real database; WireMock for external HTTP; do not mock what you do not own too much; AssertJ; `@MockBean` is deprecated in recent Boot versions in favour of `@MockitoBean` (verify for your version); test pyramid; Awaitility for async.
- **Twist (EN):** Tests pass on H2, but a PostgreSQL-specific query fails in production. What do you change?
- **Twist (AR):** الاختبارات تنجح على H2 لكن استعلاما خاصا بـ PostgreSQL يفشل في الإنتاج. ماذا تغير؟
- **Red flag:** 'JUnit and Mockito' only; makes every test a `@SpringBootTest`.

**SPR-L3-08** · Level 3 · Troubleshooting · easier: SPR-L1-01 · harder: SPR-L4-09

- **EN:** You add `spring-boot-starter-data-jpa` and suddenly the app wants a database and creates beans you never declared. How does Boot decide what to configure, and how do you override or debug it? How would you run the same jar in dev, test and prod with different settings and secrets?
- **AR:** أضفت `spring-boot-starter-data-jpa` وفجأة أصبح التطبيق يطلب قاعدة بيانات وينشئ beans لم تعرّفها. كيف يقرر Boot ما الذي يهيئه وكيف تتجاوزه أو تتتبعه؟ وكيف تشغّل نفس الـ jar في dev وtest وprod بإعدادات وأسرار مختلفة؟
- **Listen for:** auto-configuration classes registered through `AutoConfiguration.imports`; `@Conditional` annotations (`OnClass`, `OnMissingBean`, `OnProperty`); your own bean wins; `--debug` or `/actuator/conditions`; `exclude`; profiles, environment variables and config import; no secrets inside the jar.
- **Twist (EN):** A property is set in `application.yml`, in an environment variable and on the command line. Which one wins?
- **Twist (AR):** خاصية مضبوطة في `application.yml` وفي متغير بيئة وفي سطر الأوامر. أيها يفوز؟
- **Red flag:** 'it is magic'; cannot name conditions; hardcodes environment settings.

**SPR-L4-09** · Level 4 · Troubleshooting · easier: SPR-L3-05 · harder: DB-L4-08

- **EN:** A list endpoint for 100 orders is fast in dev but takes 4 seconds in production, and the database shows hundreds of nearly identical queries per request. What is happening and how do you fix it?
- **AR:** endpoint لعرض 100 طلب سريع في بيئة التطوير لكنه يستغرق 4 ثوان في الإنتاج، وقاعدة البيانات تظهر مئات الاستعلامات المتشابهة تقريبا في الطلب الواحد. ماذا يحدث وكيف تعالجه؟
- **Listen for:** the N+1 problem from lazy associations; confirm with SQL logging or Hibernate statistics; fixes: `JOIN FETCH`, entity graphs, batch fetching, DTO projections; pagination pitfalls with fetch-joined collections; `LazyInitializationException` and open-in-view.
- **Twist (EN):** Making the association `EAGER` fixes this one endpoint. What new problem do you create?
- **Twist (AR):** جعل العلاقة `EAGER` يحل مشكلة هذا الـ endpoint. ما المشكلة الجديدة التي تخلقها؟
- **Red flag:** 'add an index' or 'add a cache' without looking at the generated SQL.

## 7. REST and HTTP (API)

**API-L1-01** · Level 1 · Design · harder: API-L2-02 · replaces: 'List HTTP methods'

- **EN:** Design the HTTP endpoints for a small order API: list orders, view one order, create an order, change the shipping address, cancel an order, and delete test data. Which verbs and status codes do you use?
- **AR:** صمم نقاط النهاية HTTP لـ API صغير للطلبات: عرض الطلبات، عرض طلب واحد، إنشاء طلب، تغيير عنوان الشحن، إلغاء طلب، وحذف بيانات الاختبار. ما الأفعال (verbs) ورموز الحالة التي تستخدمها؟
- **Listen for:** GET (200); POST create (201 and a Location header); PUT or PATCH for the address; cancel as a state change or sub-resource; DELETE (204); nouns in URLs; safe vs idempotent methods (GET, HEAD, OPTIONS are safe; PUT and DELETE are idempotent).
- **Twist (EN):** Which of these requests can a browser or proxy retry automatically without risk?
- **Twist (AR):** أي من هذه الطلبات يمكن للمتصفح أو الـ proxy إعادة إرساله تلقائيا دون خطر؟
- **Red flag:** lists all nine methods including TRACE and CONNECT from memory but cannot design the API.

**API-L2-02** · Level 2 · Scenario · easier: API-L1-01 · harder: API-L3-04 · replaces: 'Difference between PUT and PATCH'

- **EN:** A mobile client sends the full user profile with PUT whenever one field changes, and a web client sometimes overwrites a field it did not know about. How would you redesign the update endpoint?
- **AR:** تطبيق الجوال يرسل ملف المستخدم كاملا بـ PUT كلما تغير حقل واحد، وتطبيق الويب أحيانا يمسح حقلا لا يعرفه. كيف تعيد تصميم endpoint التحديث؟
- **Listen for:** PUT replaces the whole resource and is idempotent; PATCH sends a partial change (JSON Merge Patch or JSON Patch), and its idempotency depends on the operation; the lost-update problem; optimistic locking with ETag and `If-Match` or a version field; tolerance of unknown fields.
- **Twist (EN):** Two users edit the same profile at the same time. What prevents a lost update?
- **Twist (AR):** مستخدمان يعدّلان نفس الملف الشخصي في نفس الوقت. ما الذي يمنع ضياع أحد التحديثين؟
- **Red flag:** 'PATCH is partial, PUT is full' and nothing about concurrency or versions; a strong answer returns 409 or 412 on a version mismatch.

**API-L2-03** · Level 2 · Design · easier: API-L1-01 · replaces: 'HTTP status codes'

- **EN:** Which status code do you return for: invalid JSON, valid JSON that fails business validation, a missing token, a valid token without permission, an unknown order id, a duplicate order creation, a downstream payment timeout, and the service being in maintenance?
- **AR:** أي رمز حالة ترجع في الحالات: JSON غير صالح، JSON صالح لكنه يخالف قواعد العمل، غياب الـ token، token صالح بلا صلاحية، رقم طلب غير موجود، إنشاء طلب مكرر، انتهاء مهلة خدمة الدفع الخارجية، الخدمة في صيانة؟
- **Listen for:** 400; 422 (or 400); 401; 403; 404; 409; 504 or 502; 503 with `Retry-After`; a consistent error body (for example ProblemDetail) without stack traces; the 401 vs 403 difference.
- **Twist (EN):** A teammate returns 200 with an error message in the body for every failure. What breaks?
- **Twist (AR):** زميلك يرجع 200 مع رسالة خطأ في الجسم لكل فشل. ما الذي ينكسر؟
- **Red flag:** mixes 401 and 403; returns 500 for everything. A strong answer explains that clients, caches, retries and monitoring depend on the status code.

**API-L3-04** · Level 3 · Troubleshooting · easier: API-L2-02 · harder: MS-L4-06 · replaces: 'What is idempotent and how can you avoid it?'

- **EN:** A mobile app calls `POST /payments`, the request times out, and the user taps 'Pay' again. Some customers are charged twice. What is wrong, and how do you make the endpoint safe to retry?
- **AR:** تطبيق جوال يستدعي `POST /payments` وتنتهي المهلة فيضغط المستخدم 'ادفع' مرة أخرى. بعض العملاء خُصم منهم المبلغ مرتين. ما الخطأ وكيف تجعل الـ endpoint آمنا لإعادة المحاولة؟
- **Listen for:** a timeout does not mean the server failed; an idempotency key generated by the client and stored with a unique constraint; a repeated key returns the stored result; atomic check-and-insert; key scope and expiry; same key with a different payload is rejected; reconciliation with the provider; disabling the button helps UX but is not a guarantee.
- **Twist (EN):** Two identical requests with the same key arrive in the same millisecond on two instances. What stops both from charging?
- **Twist (AR):** طلبان متطابقان بنفس المفتاح يصلان في نفس الميلي ثانية إلى نسختين مختلفتين. ما الذي يمنع الاثنين من الخصم؟
- **Red flag:** 'disable the button' or 'cache the request' only; an in-memory check on one instance; defines idempotency but cannot implement it.

**API-L2-05** · Level 2 · Scenario · easier: API-L1-01 · replaces: 'Content types of REST endpoints'

- **EN:** Mobile app v1 is still used by 30% of users, but you must rename a response field and return XML to one partner. How do you evolve the API without breaking anyone?
- **AR:** تطبيق الجوال v1 ما زال يستخدمه 30% من المستخدمين، لكن عليك إعادة تسمية حقل في الاستجابة وإرجاع XML لشريك واحد. كيف تطور الـ API دون كسر أحد؟
- **Listen for:** content negotiation with `Accept` and `Content-Type` (`application/json`, `application/xml`); additive changes are safe; versioning (URL or header); deprecation policy; tolerant readers; contract tests.
- **Twist (EN):** How do you know nobody still uses the old field?
- **Twist (AR):** كيف تعرف أن لا أحد ما زال يستخدم الحقل القديم؟
- **Red flag:** renames the field and tells clients to upgrade; lists content types without discussing evolution.
