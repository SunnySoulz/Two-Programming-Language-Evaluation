/**
* Authors: Hudson Boothby, Daniel Antonio, Brian Womack
* 
* Project: Rust Numerical Analyzer
* 
* Purpose:  This project will take 100,000 integers as an input from a file, numbers.txt
*              and return the integers sorted with the min, max, mean, mode, median,
*              and standard deviation
*
* Resources: https://rust-lang.org/
*
* Total uncommmented lines: 112
* File size: 7.82 Kb
*/

//Packages Required to run
use std::fs;
use std::fs::File;
use std::io::Write;
use std::time::Instant;


/**
* Main Function
* Executes upon running the program, performs the inputting from file and performs the sort, stat analysis, and print to file functions
*/
fn main() -> std::io::Result<()> {
    //File paths for input and output as strings, hardcoded
    let file_path = "numbers.txt";
    let output_path = "RustOutput.txt";
    
    //Convert input to a single string
    let file_numbers_string = fs::read_to_string(file_path).expect("Should have been able to read the file");

    //Convert string of numbers into a seperated array of 100000 numbers    
    let mut numbers:[f64;100000] = file_numbers_string.clone().split_whitespace().map(|num| num.trim().parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap();
    
    //Create path to output file, if it does not exist it is created
    let mut output:File = File::create(output_path)?;
    
    //Create a time instant tracking the moment it starts
    let start = Instant::now();
    
    //Sort the array using the function
    sort(&mut numbers);
    
    //Create an array of the computed stats
    let stats = compute_stats(numbers);
    
    //Find time elapsed since time instant was created
    let end = start.elapsed();
    
    //Print each number in sorted array to the file
    for i in numbers{writeln!(output,"{}",i)?;}
    
    //Print stats to the file
    let _ = stat_lines(stats, output);
    
    //Print the time elapsed during sorting and stat computations to the terminal
    //print!("Time elapsed is {} milliseconds", end.as_millis());


    //For Apendex   the command, the timing output, the six statistics it printed, and the first and last ten sorted values — not all hundred thousand)
    println!("Time elapsed is {} milliseconds", end.as_millis())

    println!(output,"minimum: {}",stats[0])?;
    println!(output,"maximum: {}",stats[1])?;
    println!(output,"mean: {}", stats[2])?;
    println!(output,"median: {}",stats[3])?;
    println!(output,"mode: {}",stats[4])?;
    println!(output,"standard deviation: {}",stats[5])?;

    for i in 0...10{
        println!(numbers[i])
    }

    for i in 0...10{
        println!(numbers[(numbers.length-1)-i])
    }
    
    //Required line to return a std::io::Result<()>  as needed for using files
    Ok(())
}

/**
 * Output stats to file
 * Write the stats to the given file
 */
fn stat_lines(stats:[f64;6], mut output:File) -> Result<(), Box<dyn std::error::Error>>{
    //Writes each output preceded by the title of stat being written on that line
    writeln!(output,"minimum: {}",stats[0])?;
    writeln!(output,"maximum: {}",stats[1])?;
    writeln!(output,"mean: {}", stats[2])?;
    writeln!(output,"median: {}",stats[3])?;
    writeln!(output,"mode: {}",stats[4])?;
    writeln!(output,"standard deviation: {}",stats[5])?;
    Ok(())
}

/**
 * Compute Stats function
 * This function computes all the stats and returns it as an array of 6 floats|
 * 0-min, 1-max, 2-mean, 3-median, 4-mode, 5-standard deviation
 */
fn compute_stats(array:[f64;100000])->[f64;6]{
    //Save each statistical value
    let min = min(array);
    let max = max(array);
    let mean = mean(array);
    let median = median(array);
    let mode = mode(array);
    let standard_deviation = standard_deviation(array);
    //Create the array of stats to return, 
    [min,max,mean,median,mode,standard_deviation]
}

/**
 * Sort function
 * This function will input an unsorted array and sort it using a merge sort method
 */
fn sort(array:&mut [f64]){

    //Splitting ------------------------------------------------------------------------------
    //Return the array if it is a single value or empty, base case for recursion
    if array.len() <= 1 {return;}

    //Find middle index
    let middle = array.len()/2;
    
    //Recursively call this function on the first and second half of the array given
    sort(&mut array[..middle]);
    sort(&mut array[middle..]);

    //Merging --------------------------------------------------------------------------------
    //Create temporary vector to hold values, max capacity determined by the array length given
    let mut merged = Vec::with_capacity(array.len());

    //Create temporary arrays, one holding the left side, the right
    let (left,right) = array.split_at(middle);

    //Create indices to move through arrays
    let (mut i, mut j) = (0,0);

    //Loop through and merge given arrays
    while i < left.len() && j < right.len(){
        if left[i] <= right[j]{
            merged.push(left[i]);
            i +=1;
        } else {
            merged.push(right[j]);
            j +=1;
        }
    }

    //Ensure any missed values are put into the array, sorted
    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);

    //Clone vector to array
    array.copy_from_slice(&merged);
}

/**
 * Mode function
 * This function  takes in a sorted array of f64 and returns the mode value of the array
 */
fn mode(array:[f64;100000])-> f64{
    //Create returnable mode value
    let mut mode:f64 = 0.0;
    //Create count for each time mode appears
    let mut mode_count = 0;
    //Count number of times current number appears
    let mut count = 0;
    //iterate through the numbers and count the mode
    for i in 1..array.len(){
        //First number in array, set as current mode
        if i == 0 {
            mode = array[i];
            mode_count = 1;
            count = 1;
        }
        //Number matches previous numebr
        else if array[i] == array[i-1] {
            count += 1;
            //Set new mode is mode is overtaken, but not equal
            //Notes in requirements say that if multiple modes occur, take the lowest number
            if count > mode_count{
                mode = array[i];
                mode_count = count;
            }
        }
        //Number does not match and is not the first, reset counter
        else {
            count = 1;
        }
    }
    //Return the mode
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
    //create value to find midpoint of array
    let midpoint: i64 = (array.len()/2) as i64;
    //If empty array, return 0
     if midpoint == 0{0.0}
     //Array is only one value, return value
     else if midpoint == 1 {array[1]}
     //Array is even number of values
      else if midpoint % 2 == 0 {
        //Find midpoint 1 and 2, find mean
        let index1 = (midpoint - 1) as usize;
        let index2:usize = (midpoint) as usize;
        (array[index1] + array[index2]) / 2.0
      }
      //If array has a singular midpoint
      else{
        let index:usize = (midpoint) as usize;
        array[index]
      }
}


/**
 * Max function
 * Returns largest number in sorted array
 */
fn max(array:[f64;100000]) -> f64{array[array.len()-1]}

/**
 * Min function
 * Returns smallest number in sorted array
 */
fn min(array:[f64;100000])-> f64{array[0]}

/**
 * Mean function
 * Returns the mean average of the input array
 */
fn mean(array:[f64;100000]) -> f64{
    //Value to store sum
    let mut sum:f64 = 0.0;
    //Add each value in array
    for i in array{sum += i;}
    //Divide sum by length of array
    sum / array.len() as f64
}

/**
 * Standard Deviation function
 * Returns the standard deviation of the function
 */
fn standard_deviation(array:[f64;100000]) -> f64{
    //Create a value to store the mean
    let mean_value:f64 = mean(array);
    //Create array of all the differences from median squared
    let mut sums_squared:[f64;100000] = [0.0;100000];
    for i in 0..array.len(){
        let value = array[i] as f64;
        sums_squared[i] = (value - mean_value)*(value-mean_value);
    }

    //find mean of sums squared
    let variance = mean(sums_squared);

    //Find square root of mean of sums squared
    variance.sqrt()
}
