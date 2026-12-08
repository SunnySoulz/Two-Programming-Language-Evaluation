/**
* Authors: Hudson Boothby, Dany, Brian Womack
* 
* Project: Rust Numerical Analyzer
* 
* Purpose:  This project will take 100,000 integers as an input from a file, numbers.txt
*              and return the integers sorted with the min, max, mean, mode, median,
*              and standard deviation
*/

//Packages Required to run
use std::fs;
use std::fs::File;
use std::io::Write;
use std::time::Instant;


/**
* Main Function, executes upon running the program
*/
fn main() -> std::io::Result<()> {
    let file_path = "numbers.txt";
    let output_path = "RustOutput.txt";
    let file_numbers_string = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut numbers:[f64;100000] = file_numbers_string.clone().split_whitespace().map(|num| num.trim().parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap();
    
    let start = Instant::now();       //Timer start

    sort(&mut numbers);
    
    let min = min(numbers);
    let max = max(numbers);
    let mean = mean(numbers);
    let median = median(numbers);
    let mode = mode(numbers);
    let standDev = standard_deviation(numbers);

    let end = start.elapsed();        //Timer End

    let mut output:File = File::create(output_path)?;

    for i in numbers{
        write!(output,"{}\n",i)?;
    }

    write!(output,"minimum: {}\n",min)?;
    write!(output,"maximum: {}\n",max)?;
    write!(output,"mean: {}\n", mean)?;
    write!(output,"median: {}\n",median)?;
    write!(output,"mode: {}\n",mode)?;
    write!(output,"standard deviation: {}\n",standDev)?;

    print!("Time elapsed is {} milliseconds", end.as_millis());
    
    Ok(())
}

/**
 * Sort function
 * This function will input an unsorted array and sort it using an insertion sort method
 */
fn sort(array:&mut [f64]){
    
    if array.len() <= 1 {return}

    let middle = array.len()/2;

    sort(&mut array[..middle]);
    sort(&mut array[middle..]);

    let mut merged = Vec::with_capacity(array.len());

    let (left,right) = array.split_at(middle);
    let (mut i, mut j) = (0,0);

    while i < left.len() && j < right.len(){
        if left[i] <= right[j]{
            merged.push(left[i]);
            i +=1;
        } else {
            merged.push(right[j]);
            j +=1;
        }
    }

    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);

    array.copy_from_slice(&merged);

    

}



/**
 * Mode function
 * This function  takes in an array of f64 and returns the mode value of the array
 */
fn mode(array:[f64;100000])-> f64{
    let mut mode:f64 = 0.0;
    let mut mode_count = 0;
    let mut count = 0;
    for i in 1..array.len(){
        if i == 0 {
            mode = array[i];
            mode_count = 1;
            count = 1;
        }
        else if array[i] == array[i-1] {
            count += 1;
            if count > mode_count{
                mode = array[i];
                mode_count = count;
            }
        }
        else {
            count = 1;
        }
    }
    mode
}

/**
 * Median function
 * This function takes in an array of f64 and returns the median value of the array
 * Case 1: Empty array, returns 0
 * Case 2: Array of length 1, returns the value
 * Case 3: Even Length array, returns the mean of the two middle values
 * Case 4: Odd length greater than 1, returns the exact middle value of the array
 */
fn median(array:[f64;100000]) -> f64{
    let length = array.len() as i32;
    let length = length / 2;
     if length == 0{
          0.0
     }
     else if length == 1 {
           array[1]
     }
      else if length % 2 == 0 {
        let index1 = (length / 2 - 1) as usize;
        let index2:usize = (length/2) as usize;
            (array[index1] + array[index2]) / 2.0
      }
      else{
        let index:usize = (length/2) as usize;
           array[index]
      }
}


/**
 * Max function
 * Returns largest number in sorted array
 */
fn max(array:[f64;100000]) -> f64{
      array[array.len()-1]
}

/**
 * Min function
 * returns smallest number in sorted array
 */
fn min(array:[f64;100000])-> f64{
       array[0]
}

/**
 * Mean function
 * returns the mean average of the input array
 */
fn mean(array:[f64;100000]) -> f64{
    let mut sum:f64 = 0.0;
    for i in array{
        sum += i;
    }
    sum / array.len() as f64

}

/**
 * Standard Deviation function
 * returns the standard deviation of the function
 */
fn standard_deviation(array:[f64;100000]) -> f64{
    let mean_value:f64 = mean(array);
    let mut sums_squared:[f64;100000] = [0.0;100000];
    for i in 0..array.len(){
        let value = array[i] as f64;
        sums_squared[i] = (value - mean_value)*(value-mean_value);
    }
    let variance = mean(sums_squared);
    variance.sqrt()
}