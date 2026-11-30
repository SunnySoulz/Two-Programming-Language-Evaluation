
// Rust  median method
define median(array:i32[]) -> double{
 let length = array.length / 2
     if array.length == 0
          0 as double;
     else if  array.length == 1
           array[1] as double;
      else if length % 2 == 0
            (array[length -1] + array[length])/2 as double;
      else
           array[length/2] as double;
}


// Max and min Rust
define max(array:i32[]) -> i32{
      array[array.length-1]
}

define min(array:i32[])-> i32{
       array[0]
}


// principal idea for mean is
Sum: i128 = 0

for a in array{
    Sum += a as i128
}

Sum / array.length as double;

// Principal idea for standard deviation is
Mean = mean(array)

Sums_squared = array of equal length to given array

for i in 0...array.length{
    Sums_squared[i] = ((array[i] -    mean)* (array[i] - mean))
}

Variance mean(Sums_squared)

sqrt(variance)