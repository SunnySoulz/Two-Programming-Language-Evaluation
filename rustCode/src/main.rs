fn main() {
    println!("Hello, world!");
    let list = [1,2,3,4,5];
    print!("{}",median(&list));
}


// Rust  median method
fn median(array:&[i32]) -> f64{
    let length = array.len() as i32;
    let length = length / 2;
     if length == 0{
          0 as f64
     }
     else if length == 1 {
           array[1] as f64
     }
      else if length % 2 == 0 {
        let index1 = (length / 2 - 1) as usize;
        let index2:usize = (length/2) as usize;
            ((array[index1] + array[index2]) / 2) as f64
      }
      else{
        let index:usize = (length/2) as usize;
           array[index] as f64
      }
}


// Max and min Rust
fn max(array:&[i32]) -> i32{
      array[(array.len()-1) as usize]
}

fn min(array:&mut [i32])-> i32{
       array[0]
}


// principal idea for mean is

fn mean(array:&[i32]) -> f64{
    let mut sum:i128 = 0;

    for i in array{
        sum += *i as i128;
    }

    (sum / array.len() as i128) as f64

}

fn average(array:&[f64]) -> f64{
    let mut sum:f64 = 0 as f64;

    for i in array{
        sum += *i as f64;
    }

    sum / array.len() as f64


}

fn standard_deviation(array:&[i32]) -> f64{
    let mean:f64 = mean(array);
    let mut sums_squared:[f64;100000] = [0.0;100000];

    for i in 0..array.len(){
        let value = array[i] as f64;
        sums_squared[i] = (value - mean)*(value-mean);
    }
    
    let variance = average(&sums_squared);

    variance.sqrt() as f64

}