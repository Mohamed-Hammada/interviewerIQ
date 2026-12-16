Sure, here are 20 other common interview questions for Java developers:

1. Write a function to reverse a string.
```java
public String reverseString(String str) {
    StringBuilder reversed = new StringBuilder();
    for (int i = str.length() - 1; i >= 0; i--) {
        reversed.append(str.charAt(i));
    }
    return reversed.toString();
}
```

2. Implement a function to check if a string is a palindrome.
```java
public boolean isPalindrome(String str) {
    int left = 0;
    int right = str.length() - 1;
    while (left < right) {
        if (str.charAt(left) != str.charAt(right)) {
            return false;
        }
        left++;
        right--;
    }
    return true;
}
```

3. Write a method to find the nth Fibonacci number.
```java
public int fibonacci(int n) {
    if (n <= 1) {
        return n;
    }
    int prev = 0;
    int curr = 1;
    for (int i = 2; i <= n; i++) {
        int temp = curr;
        curr += prev;
        prev = temp;
    }
    return curr;
}
```

4. Implement a function to find the maximum number in an array.
```java
public int findMax(int[] nums) {
    int max = Integer.MIN_VALUE;
    for (int num : nums) {
        if (num > max) {
            max = num;
        }
    }
    return max;
}
```

5. Write a program to check if a number is prime.
```java
public boolean isPrime(int n) {
    if (n <= 1) {
        return false;
    }
    for (int i = 2; i <= Math.sqrt(n); i++) {
        if (n % i == 0) {
            return false;
        }
    }
    return true;
}
```

6. Implement a function to find the factorial of a number.
```java
public int factorial(int n) {
    if (n == 0) {
        return 1;
    }
    int result = 1;
    for (int i = 1; i <= n; i++) {
        result *= i;
    }
    return result;
}
```

7. Write a method to check if two strings are anagrams.
```java
public boolean areAnagrams(String s1, String s2) {
    if (s1.length() != s2.length()) {
        return false;
    }
    char[] chars1 = s1.toCharArray();
    char[] chars2 = s2.toCharArray();
    Arrays.sort(chars1);
    Arrays.sort(chars2);
    return Arrays.equals(chars1, chars2);
}
```

8. Implement a function to remove duplicates from a sorted array.
```java
public int[] removeDuplicates(int[] nums) {
    if (nums.length == 0) {
        return new int[0];
    }
    int index = 0;
    for (int i = 1; i < nums.length; i++) {
        if (nums[i] != nums[index]) {
            index++;
            nums[index] = nums[i];
        }
    }
    return Arrays.copyOf(nums, index + 1);
}
```

9. Write a program to find the longest substring without repeating characters.
```java
public int lengthOfLongestSubstring(String s) {
    int maxLength = 0;
    int left = 0;
    Map<Character, Integer> charIndexMap = new HashMap<>();
    for (int right = 0; right < s.length(); right++) {
        char c = s.charAt(right);
        if (charIndexMap.containsKey(c)) {
            left = Math.max(left, charIndexMap.get(c) + 1);
        }
        charIndexMap.put(c, right);
        maxLength = Math.max(maxLength, right - left + 1);
    }
    return maxLength;
}
```

10. Implement a function to reverse a linked list.
```java
public ListNode reverseList(ListNode head) {
    ListNode prev = null;
    ListNode curr = head;
    while (curr != null) {
        ListNode nextTemp = curr.next;
        curr.next = prev;
        prev = curr;
        curr = nextTemp;
    }
    return prev;
}
```

11. Write a method to check if a binary tree is balanced.
```java
public boolean isBalanced(TreeNode root) {
    return height(root) != -1;
}

private int height(TreeNode node) {
    if (node == null) {
        return 0;
    }
    int leftHeight = height(node.left);
    int rightHeight = height(node.right);
    if (leftHeight == -1 || rightHeight == -1 || Math.abs(leftHeight - rightHeight) > 1) {
        return -1;
    }
    return Math.max(leftHeight, rightHeight) + 1;
}
```

12. Implement a function to find the intersection of two arrays.
```java
public int[] intersection(int[] nums1, int[] nums2) {
    Set<Integer> set1 = new HashSet<>();
    Set<Integer> intersect = new HashSet<>();
    for (int num : nums1) {
        set1.add(num);
    }
    for (int num : nums2) {
        if (set1.contains(num)) {
            intersect.add(num);
        }
    }
    int[] result = new int[intersect.size()];
    int index = 0;
    for (int num : intersect) {
        result[index++] = num;
    }
    return result;
}
```

13. Write a method to implement a stack using arrays.
```java
class MyStack {
    private int[] arr;
    private int top;
    
    public MyStack(int capacity) {
        arr = new int[capacity];
        top = -1;
    }
    
    public void push(int x) {
        arr[++top] = x;
    }
    
    public int pop() {
        return arr[top--];
    }
    
    public int peek() {
        return arr[top];
    }
    
    public boolean isEmpty() {
        return top == -1;
    }
}
```

14. Implement a function to find the missing number in an array of integers.
```java
public int missingNumber(int[] nums) {
    int n = nums.length;
    int expectedSum = n * (n + 1) / 2;
    int actualSum = 0;
    for (int num : nums) {
        actualSum += num;
    }
    return expectedSum - actualSum;
}
```

15. Write a program to find the common elements between two arrays.
```java
public List<Integer> findCommonElements(int[] nums1, int[] nums2) {
    Set<Integer> set = new HashSet<>();
    for (int num : nums1) {
        set.add(num);
    }
    List<Integer> commonElements = new ArrayList<>();
    for (int num : nums2) {
        if (set.contains(num)) {
            commonElements.add(num);
        }
    }
    return commonElements;
}
```

16. Implement a function to find the longest common prefix among an array of strings.
```java
public String longestCommonPrefix(String[] strs) {
    if (strs.length == 0) {
        return "";
    }


    String prefix = strs[0];
    for (int i = 1; i < strs.length; i++) {
        while (strs[i].indexOf(prefix) != 0) {
            prefix = prefix.substring(0, prefix.length() - 1);
            if (prefix.isEmpty()) {
                return "";
            }
        }
    }
    return prefix;
}
```

17. Write a method to merge two sorted arrays into a single sorted array.
```java
public int[] mergeSortedArrays(int[] nums1, int[] nums2) {
    int[] merged = new int[nums1.length + nums2.length];
    int i = 0, j = 0, k = 0;
    while (i < nums1.length && j < nums2.length) {
        if (nums1[i] < nums2[j]) {
            merged[k++] = nums1[i++];
        } else {
            merged[k++] = nums2[j++];
        }
    }
    while (i < nums1.length) {
        merged[k++] = nums1[i++];
    }
    while (j < nums2.length) {
        merged[k++] = nums2[j++];
    }
    return merged;
}
```

18. Implement a function to find the median of two sorted arrays.
```java
public double findMedianSortedArrays(int[] nums1, int[] nums2) {
    int m = nums1.length;
    int n = nums2.length;
    int[] merged = new int[m + n];
    int i = 0, j = 0, k = 0;
    while (i < m && j < n) {
        if (nums1[i] < nums2[j]) {
            merged[k++] = nums1[i++];
        } else {
            merged[k++] = nums2[j++];
        }
    }
    while (i < m) {
        merged[k++] = nums1[i++];
    }
    while (j < n) {
        merged[k++] = nums2[j++];
    }
    if ((m + n) % 2 == 0) {
        return (merged[(m + n) / 2 - 1] + merged[(m + n) / 2]) / 2.0;
    } else {
        return merged[(m + n) / 2];
    }
}
```

19. Write a method to check if a string contains only digits.
```java
public boolean containsOnlyDigits(String str) {
    for (char c : str.toCharArray()) {
        if (!Character.isDigit(c)) {
            return false;
        }
    }
    return true;
}
```

20. Implement a function to find all permutations of a string.
```java
public List<String> permute(String str) {
    List<String> result = new ArrayList<>();
    permuteHelper(str.toCharArray(), 0, result);
    return result;
}

private void permuteHelper(char[] chars, int index, List<String> result) {
    if (index == chars.length) {
        result.add(new String(chars));
        return;
    }
    for (int i = index; i < chars.length; i++) {
        swap(chars, index, i);
        permuteHelper(chars, index + 1, result);
        swap(chars, index, i);
    }
}

private void swap(char[] chars, int i, int j) {
    char temp = chars[i];
    chars[i] = chars[j];
    chars[j] = temp;
}
```

These questions cover a range of topics commonly encountered in Java interviews, including string manipulation, array manipulation, recursion, data structures, and algorithms. Good luck with your interview preparation!